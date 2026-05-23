#!/usr/bin/env python3
"""Send a synthetic Sentry event and write a matching local error log."""

from __future__ import annotations

import argparse
import datetime as dt
import json
import pathlib
import sys
import urllib.parse
import urllib.request
import uuid


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Send a demo error to Sentry and create a local error.log for Triage CLI."
    )
    parser.add_argument(
        "--dsn",
        required=True,
        help="Sentry project DSN from Project Settings > Client Keys.",
    )
    parser.add_argument(
        "--log-file",
        default="demo-error.log",
        help="Path where the local demo error log should be written.",
    )
    parser.add_argument(
        "--release",
        default="triage-cli-demo@0.1.0",
        help="Release name to attach to the Sentry event.",
    )
    parser.add_argument(
        "--environment",
        default="local-demo",
        help="Environment name to attach to the Sentry event.",
    )
    return parser.parse_args()


def envelope_url_from_dsn(dsn: str) -> str:
    parsed = urllib.parse.urlparse(dsn)
    if not parsed.scheme or not parsed.hostname:
        raise ValueError("The DSN must look like https://publicKey@host/projectId")

    parts = [part for part in parsed.path.split("/") if part]
    if not parts:
        raise ValueError("The DSN path must end with a Sentry project id")

    project_id = parts[-1]
    prefix = "/" + "/".join(parts[:-1]) if len(parts) > 1 else ""
    netloc = parsed.hostname
    if parsed.port:
        netloc = f"{netloc}:{parsed.port}"

    return f"{parsed.scheme}://{netloc}{prefix}/api/{project_id}/envelope/"


def build_event(release: str, environment: str) -> tuple[str, dict]:
    event_id = uuid.uuid4().hex
    timestamp = dt.datetime.now(dt.timezone.utc).isoformat()
    event = {
        "event_id": event_id,
        "timestamp": timestamp,
        "platform": "python",
        "level": "error",
        "logger": "triage.demo",
        "release": release,
        "environment": environment,
        "message": "TriageDemoError: demo terminal fix smoke test",
        "tags": {
            "triage_demo": "true",
            "tool": "triage-cli",
        },
        "exception": {
            "values": [
                {
                    "type": "TriageDemoError",
                    "value": "demo terminal fix smoke test",
                    "stacktrace": {
                        "frames": [
                            {
                                "filename": "src/parser/stacktrace.rs",
                                "function": "parse_error",
                                "lineno": 24,
                                "in_app": True,
                            }
                        ]
                    },
                }
            ]
        },
    }
    return event_id, event


def build_envelope(dsn: str, event: dict) -> bytes:
    now = dt.datetime.now(dt.timezone.utc).isoformat()
    envelope_header = {"dsn": dsn, "sent_at": now}
    item_header = {"type": "event", "content_type": "application/json"}
    lines = [
        json.dumps(envelope_header, separators=(",", ":")),
        json.dumps(item_header, separators=(",", ":")),
        json.dumps(event, separators=(",", ":")),
    ]
    return ("\n".join(lines) + "\n").encode("utf-8")


def write_local_log(path: pathlib.Path, event_id: str) -> None:
    path.write_text(
        "\n".join(
            [
                "TriageDemoError: demo terminal fix smoke test",
                f"Sentry event id: {event_id}",
                '  File "src/parser/stacktrace.rs", line 24, in parse_error',
                "error: demo terminal fix smoke test",
                "",
            ]
        ),
        encoding="utf-8",
    )


def main() -> int:
    args = parse_args()
    event_id, event = build_event(args.release, args.environment)
    url = envelope_url_from_dsn(args.dsn)
    body = build_envelope(args.dsn, event)

    request = urllib.request.Request(
        url,
        data=body,
        method="POST",
        headers={"Content-Type": "application/x-sentry-envelope"},
    )

    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            status = response.status
    except Exception as exc:
        print(f"Failed to send Sentry demo event: {exc}", file=sys.stderr)
        return 1

    log_path = pathlib.Path(args.log_file)
    write_local_log(log_path, event_id)

    print(f"Sent Sentry demo event {event_id} with HTTP {status}.")
    print(f"Wrote local log to {log_path}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
