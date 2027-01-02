//! Check for interrupted saves before map options use the project files.
use super::*;
use polished_map_project::{
    ProjectError,
    recovery::{self as saves, Action, Report, State},
};
use std::{collections::VecDeque, path::Path, time::Duration};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Choice {
    Apply(Action),
    Skip,
    Cancel,
}

type ResultQueue = Result<VecDeque<Report>, String>;

pub(super) struct Review {
    reports: VecDeque<Report>,
    worker: Option<mpsc::Receiver<ResultQueue>>,
}

impl Review {
    pub(super) fn begin(root: &Path) -> Result<Option<Self>, ProjectError> {
        if !saves::has_journals(root)? {
            return Ok(None);
        }
        let root = root.to_owned();
        let mut review = Self {
            reports: VecDeque::new(),
            worker: None,
        };
        review.start(move || saves::inspect_assets(&root).map(Into::into));
        Ok(Some(review))
    }

    fn start(
        &mut self,
        task: impl FnOnce() -> Result<VecDeque<Report>, ProjectError> + Send + 'static,
    ) {
        let (tx, rx) = mpsc::channel();
        self.worker = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(task().map_err(|error| error.to_string()));
        });
    }

    pub(super) fn ready(&self) -> bool {
        self.worker.is_none() && !self.reports.is_empty()
    }
}

fn description(form: &OpenForm, report: &Report) -> String {
    use std::fmt::Write;
    let mut message = format!(
        "Interrupted save in {}\n{}\n\n",
        form.root,
        report.journal().display()
    );
    for target in report.files() {
        let state = match target.state() {
            State::Absent => "New file, not yet written",
            State::Original => "Original",
            State::Saved if target.remove_on_rollback() => "New file, removed on rollback",
            State::Saved => "Saved",
            State::Unchanged => "Unchanged",
            State::Conflict => "Changed or missing",
        };
        let _ = writeln!(message, "{} — {state}", target.path().display());
    }
    if let Some(reason) = report.blocked() {
        let _ = write!(message, "\nRecovery is unavailable. {reason}\n");
    } else {
        message.push_str(
            "\nFinish Save writes the remaining changes. Roll Back restores the original files.\n",
        );
    }
    message.push_str(
        "Skip keeps the current files and the recovery folder. Cancel stops the open operation.",
    );
    message
}

impl Editor {
    pub(super) fn poll_recovery(&mut self, ctx: &egui::Context) {
        let Some(form) = &mut self.open_form else {
            return;
        };
        let Some(review) = &mut form.recovery else {
            return;
        };
        if let Some(worker) = &review.worker {
            match worker.try_recv() {
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(25));
                    return;
                }
                Ok(Ok(queue)) => {
                    review.worker = None;
                    review.reports = queue;
                }
                result => {
                    self.error = Some(match result {
                        Ok(Err(message)) => message,
                        _ => "The recovery worker stopped. Check the project again.".into(),
                    });
                    self.status = "Recovery failed".into();
                    self.open_form = None;
                    return;
                }
            }
        }
        if review.reports.is_empty() {
            form.recovery = None;
            if let Err(error) = form.read_choices() {
                self.open_form = None;
                self.error = Some(error.to_string());
            }
        }
    }

    pub(super) fn recovery_dialog(&mut self, ctx: &egui::Context) {
        let Some(form) = &mut self.open_form else {
            return;
        };
        let Some(report) = form.recovery.as_ref().and_then(|r| r.reports.front()) else {
            return;
        };
        let message = description(form, report);
        let Some(choice) = message_dialog::recovery(
            ctx,
            &message,
            report.blocked().is_some(),
            self.windows_dialogs,
        ) else {
            return;
        };
        let review = form.recovery.as_mut().expect("current recovery report");
        let report = review.reports.pop_front().expect("displayed report");
        match choice {
            Choice::Cancel => self.open_form = None,
            Choice::Skip => {}
            Choice::Apply(action) => {
                let remaining = std::mem::take(&mut review.reports);
                review.start(move || {
                    report.apply(action)?;
                    Ok(remaining)
                });
            }
        }
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests;
