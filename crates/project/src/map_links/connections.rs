//! Direct map connections. A connection never starts a recursive search.
use super::*;

/// Edge of the active map where a neighbor appears.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// Upper edge.
    North,
    /// Lower edge.
    South,
    /// Left edge.
    West,
    /// Right edge.
    East,
}

/// Position and identity of one connected map. One event cell is half a block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connection {
    /// Direction from the active map.
    pub edge: Edge,
    /// Signed offset along the edge, in event cells.
    pub offset: i32,
    /// Gap in event cells. A negative gap puts the neighbor under the active map.
    pub gap: i32,
    /// True for an editor-only `fake_connection`.
    pub preview_only: bool,
    /// File and map identity to use for navigation.
    pub target: MapDestination,
}

impl Connection {
    /// Get the neighbor origin in event cells, relative to the active map.
    /// Both input sizes specify the width and height in blocks.
    pub fn origin(&self, current: [u16; 2], neighbor: [u16; 2]) -> [i32; 2] {
        let [w, h] = current.map(|x| i32::from(x) * 2);
        let [nw, nh] = neighbor.map(|x| i32::from(x) * 2);
        match self.edge {
            Edge::North => [self.offset, (-nh).saturating_sub(self.gap)],
            Edge::South => [self.offset, h.saturating_add(self.gap)],
            Edge::West => [(-nw).saturating_sub(self.gap), self.offset],
            Edge::East => [w.saturating_add(self.gap), self.offset],
        }
    }
}

fn half_blocks(token: &str) -> Option<i32> {
    let negative = token.starts_with('-');
    let token = token
        .strip_prefix('-')
        .or_else(|| token.strip_prefix('+'))
        .unwrap_or(token);
    let whole = token.strip_suffix(".5").unwrap_or(token);
    if !whole.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let n = whole.parse::<u16>().ok().filter(|v| *v <= 512)?;
    let amount = 2 * i32::from(n) + i32::from(whole.len() != token.len());
    Some(if negative { -amount } else { amount })
}

fn parse(
    line: &str,
    root: &ProjectRoot,
    index: &Index<'_>,
    doc: &MapDocument,
) -> Option<Connection> {
    let (command, args) = macro_args(line, false)?;
    let preview_only = match command {
        "connection" => false,
        "fake_connection" => true,
        _ => return None,
    };
    let [direction, label, constant, along, extra @ ..] = args.as_slice() else {
        return None;
    };
    if !symbol(label) || !symbol(constant) {
        return None;
    }
    let edge = match *direction {
        "north" => Edge::North,
        "south" => Edge::South,
        "west" => Edge::West,
        "east" => Edge::East,
        _ => return None,
    };
    let gap = match extra {
        [] => 0,
        [distance] if preview_only => half_blocks(distance)?,
        _ => return None,
    };
    let offset = half_blocks(along)?;
    let target = if index.labels.iter().any(|(key, _)| key == constant) {
        let target = index.target(root, doc.path(), constant, label).ok()?;
        if target.label() != Some(*label) {
            return None;
        }
        target
    } else {
        let path = crate::events::sibling_map_path(doc.path(), label).ok()?;
        MapDestination::from(path)
    };
    if !target.path().is_file() || root.resolve(target.path()).is_err() {
        return None;
    }
    Some(Connection {
        edge,
        offset,
        gap,
        preview_only,
        target,
    })
}

/// Return direct, static connections in declaration order. Omit unresolved, ambiguous
/// or unsupported neighbors. Limit each preview to 16 maps.
///
/// # Errors
/// Reports invalid project paths, unreadable headers and oversized tables.
pub fn map_connections(map: &impl AsRef<MapDocument>) -> Result<Vec<Connection>, ProjectError> {
    let doc = map.as_ref();
    if doc.metadata().root.is_none() || !doc.has_backing_file() {
        return Ok(Vec::new());
    }
    let root = doc.project()?;
    let attributes = attributes_path(root)?;
    let source = if let Some(path) = &attributes {
        path.clone()
    } else {
        let name = &doc.metadata().name;
        if !symbol(name) {
            return Ok(Vec::new());
        }
        let Some(path) = table(
            root,
            &[
                &format!("data/maps/headers/{name}.asm"),
                &format!("data/mapHeaders/{name}.asm"),
            ],
        )?
        else {
            return Ok(Vec::new());
        };
        path
    };
    let data = text(root, &source, MAX_FILE)?;
    let mut active = false;
    let mut lines = Vec::new();
    for line in data.lines() {
        if let Some((label, constant)) = header(line) {
            active = label == doc.metadata().name
                && (constant == doc.metadata().constant
                    || line.trim_start().starts_with("map_header "));
        } else if active
            && matches!(
                line.split_whitespace().next(),
                Some("connection" | "fake_connection")
            )
        {
            lines.push(line.to_owned());
            if lines.len() >= 16 {
                break;
            }
        }
    }
    if lines.is_empty() {
        return Ok(Vec::new());
    }
    let tables = Tables::with_headers(root, attributes.map(|path| (path, data)))?;
    let index = tables.index()?;
    Ok(lines
        .into_iter()
        .filter_map(|line| parse(&line, root, &index, doc))
        .collect())
}
