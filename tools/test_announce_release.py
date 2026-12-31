"""Check publication rules with a local test double. Never contact Discord."""

import http.client
import json
import os
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from announce_release import REPOSITORY, announcement, main, send

URL = "https://discord.com/api/webhooks/123/example.testing-token"
SECRET = "PRET_POLISHED_MAP_WEBHOOK_URL"


def published():
    return {
        "action": "published",
        "repository": {"full_name": REPOSITORY, "private": False},
        "release": {
            "tag_name": "v1.1.0",
            "name": "@everyone",
            "body": "<@123>",
            "draft": False,
            "prerelease": False,
        },
    }


@patch("announce_release.http.client.HTTPSConnection")
class AnnouncementTests(unittest.TestCase):
    def test_publication_sends_only_the_version_and_link(self, connect):
        connection = connect.return_value
        connection.getresponse.return_value.status = 200
        with TemporaryDirectory() as directory:
            path = Path(directory) / "event.json"
            path.write_text(json.dumps(published()), encoding="utf-8")
            with patch.dict(os.environ, {
                SECRET: URL, "GITHUB_EVENT_NAME": "release", "GITHUB_EVENT_PATH": str(path)
            }, clear=True):
                main()
        connect.assert_called_once_with("discord.com", timeout=15)
        connection.request.assert_called_once()
        args, kwargs = connection.request.call_args
        self.assertEqual(args, ("POST", "/api/webhooks/123/example.testing-token?wait=true"))
        self.assertEqual(json.loads(kwargs["body"]), {
            "content": f"Polished Map NG 1.1.0 is available. https://github.com/{REPOSITORY}/releases/tag/v1.1.0",
            "allowed_mentions": {"parse": []},
        })
        connection.close.assert_called_once()

    def test_other_actions_tags_drafts_and_forks(self, connect):
        for field, key, values in [
            ("release", "tag_name", ["dev-123", "v1.1.0-rc.1", "v1.1.0\n", "v1.2", "v1.1.0 @everyone"]),
            ("release", "draft", [True, None]),
            ("release", "prerelease", [True, None]),
            ("repository", "full_name", ["other/repo"]),
            ("repository", "private", [True, None]),
        ]:
            for value in values:
                event = published()
                event[field][key] = value
                self.assertIsNone(announcement(event))
        for action in ["created", "edited", "released", "deleted", "unpublished"]:
            self.assertIsNone(announcement(dict(published(), action=action)))
        connect.assert_not_called()

    def test_no_secret_or_unrelated_event(self, connect):
        with patch.dict(os.environ, {"GITHUB_EVENT_NAME": "release"}, clear=True):
            main()
        for event in ["push", "issues", "pull_request", "workflow_dispatch"]:
            with patch.dict(os.environ, {SECRET: URL, "GITHUB_EVENT_NAME": event}, clear=True):
                main()
        connect.assert_not_called()

    def test_bad_url_and_failed_delivery_do_not_expose_the_url(self, connect):
        for url in [URL.replace("discord.com", "example.org"), URL + "?foo=bar", URL.replace("https", "http")]:
            with self.assertRaises(SystemExit) as error:
                send(url, {})
            self.assertNotIn("example.testing-token", str(error.exception))
        connect.assert_not_called()
        connection = connect.return_value
        for status in [302, 400, 429, 500]:
            connection.getresponse.return_value.status = status
            with self.assertRaisesRegex(SystemExit, f"HTTP {status}"):
                send(URL, {})
        for failure in [OSError(URL), http.client.HTTPException(URL)]:
            connection.request.side_effect = failure
            with self.assertRaises(SystemExit) as error:
                send(URL, {})
            self.assertNotIn("example.testing-token", str(error.exception))
        self.assertEqual(connection.close.call_count, 6)
        self.assertEqual(connection.request.call_count, 6)
