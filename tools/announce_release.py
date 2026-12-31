"""Send one public stable release link to Discord. LGPL-3.0-only."""

import http.client
import json
import os
from pathlib import Path
import re

REPOSITORY = "vulcandth/polished-map-ng"
TAG = re.compile(r"v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")
WEBHOOK = re.compile(r"https://discord\.com(/api/webhooks/[0-9]+/[A-Za-z0-9._-]+)")


def announcement(event):
    """Use the approved tag format. Keep release notes and user names out of the message."""
    repo = event.get("repository", {})
    release = event.get("release", {})
    if (
        event.get("action") != "published"
        or repo.get("full_name") != REPOSITORY
        or repo.get("private") is not False
        or release.get("draft") is not False
        or release.get("prerelease") is not False
    ):
        return None
    tag = release.get("tag_name", "")
    if not TAG.fullmatch(tag):
        return None
    link = f"https://github.com/{REPOSITORY}/releases/tag/{tag}"
    return {
        "content": f"Polished Map NG {tag[1:]} is available. {link}",
        "allowed_mentions": {"parse": []},
    }


def send(url, message):
    """Request confirmation from Discord. Do not follow redirects or log request data."""
    match = WEBHOOK.fullmatch(url)
    if not match:
        raise SystemExit("Check the Discord webhook URL in the repository secret.")
    connection = http.client.HTTPSConnection("discord.com", timeout=15)
    try:
        connection.request(
            "POST",
            match[1] + "?wait=true",
            body=json.dumps(message).encode("utf-8"),
            headers={"Content-Type": "application/json"},
        )
        status = connection.getresponse().status
    except (OSError, http.client.HTTPException):
        raise SystemExit("Could not confirm delivery. Check the channel before a retry.") from None
    finally:
        connection.close()
    if status != 200:
        raise SystemExit(f"Discord did not confirm delivery (HTTP {status}).")
    print("Discord confirmed delivery.")


def main():
    """Ignore other events and repositories without a configured webhook."""
    if os.environ.get("GITHUB_EVENT_NAME") != "release":
        return
    url = os.environ.get("PRET_POLISHED_MAP_WEBHOOK_URL")
    if not url:
        print("No release webhook is configured. No message was sent.")
        return
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text(encoding="utf-8"))
    message = announcement(event)
    if message is not None:
        send(url, message)


if __name__ == "__main__":
    main()
