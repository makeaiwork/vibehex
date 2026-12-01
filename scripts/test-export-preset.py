"""Tests for scripts/export-preset: only allow-listed keys leave settings.json."""

import importlib.machinery
import importlib.util
import json
import pathlib
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parent / "export-preset"
LOADER = importlib.machinery.SourceFileLoader("export_preset", str(SCRIPT))
SPEC = importlib.util.spec_from_loader("export_preset", LOADER)
export_preset = importlib.util.module_from_spec(SPEC)
LOADER.exec_module(export_preset)

SECRETS = [
    "sk-or-v1-secret",
    "jev-secret-key",
    "http://127.0.0.1:1234/v1",
    "/Users/someone/Meetings",
    "/Users/someone/Captures",
    "MacBook Pro Microphone",
    "work@example.com",
    "com.tinyspeck.slackmacgap",
    "github.com",
    "nightly",
]

FIXTURE = {
    "microphone": "MacBook Pro Microphone",
    "shortcut_mode": "toggle",
    "double_tap_lock": True,
    "dictation_hotkey": {"keys": [{"modifier": "option", "side": "right"}]},
    "stop_hotkey": {"keys": [{"code": 36, "label": "Return"}]},
    "raw_dictation_hotkey": None,
    "sound_effects": False,
    "transcription": {"model": "orukeet", "language": "ru"},
    "transcription_recents": ["orukeet", "parakeet_v3"],
    "dictation_processing": {
        "default_mode": {
            "name": "Global",
            "applications": ["com.tinyspeck.slackmacgap"],
            "browser_hosts": ["github.com"],
            "post_processing": {"enabled": True, "prompt": "Keep English terms."},
        },
        "modes": [{"name": "Slack", "applications": ["com.tinyspeck.slackmacgap"]}],
        "server": {
            "runs_on": "local",
            "url": "http://127.0.0.1:1234/v1",
            "openrouter_api_key": "sk-or-v1-secret",
            "local_model": "gemma-4-e4b-it",
            "codex_model": "gpt-6.1-terra",
            "codex_effort": "low",
        },
    },
    "meetings": {
        "enabled": True,
        "output_folder": "/Users/someone/Meetings",
        "retention": "month",
        "providers": ["zoom"],
        "calendar": {"connected": True, "excluded_calendars": ["work@example.com"]},
        "notes": {"writer": "codex:gpt-6.1-terra", "effort": "medium"},
    },
    "capture": {
        "folder": "/Users/someone/Captures",
        "routing": {"jevApiKey": "jev-secret-key", "jev": "https://jev.example"},
    },
    "files": {"cleanup_engine": "codex", "last_folder": "/Users/someone/Captures"},
    "assistant": {"engine": "codex", "read_recordings": True},
    "labs": {
        "russian_vibe_coding": True,
        "files": True,
        "sidebar_collapsed": True,
        "app_model_switching": True,
        "groups": {"fits": True},
    },
    "updates": {"channel": "nightly"},
    "migrations": ["a", "b"],
    "vocabulary": [
        {"term": "Claude Code", "sounds_like": ["клод код"]},
        "GitHub",
        {"term": " "},
        {"term": "Monki", "sounds_like": ["монки"]},
        "MONKI",
        {"term": " monki "},
        {"term": "DingDone", "sounds_like": ["дингдан"]},
        "Ding Done",
        "ding-done",
    ],
}


class ExportTest(unittest.TestCase):
    def setUp(self):
        self.preset = export_preset.export(FIXTURE)
        self.text = json.dumps(self.preset, ensure_ascii=False)

    def test_no_secret_path_or_personal_value_survives(self):
        for secret in SECRETS:
            self.assertNotIn(secret, self.text)

    def test_no_denied_key_survives(self):
        for part in ("settings", "shortcuts"):
            for key in self.preset[part]:
                self.assertIsNone(export_preset.DENIED.search(key), key)
        for key in ("microphone", "labs.sidebar_collapsed", "labs.app_model_switching",
                    "labs.groups", "assistant.engine",
                    "meetings.providers", "dictation_processing.server.url",
                    "transcription_recents", "sound_effects"):
            self.assertNotIn(key, self.preset["settings"])
            self.assertNotIn(key, self.preset["shortcuts"])

    def test_what_a_preset_carries(self):
        settings = self.preset["settings"]
        self.assertEqual(settings["transcription.model"], "orukeet")
        self.assertEqual(settings["dictation_processing.server.runs_on"], "local")
        self.assertEqual(settings["meetings.notes.writer"], "codex:gpt-6.1-terra")
        self.assertEqual(settings["meetings.retention"], "month")
        self.assertEqual(settings["labs.russian_vibe_coding"], True)
        self.assertEqual(settings["dictation_processing.default_mode.cleanup"], True)
        self.assertEqual(self.preset["prompt"], "Keep English terms.")
        self.assertEqual(
            self.preset["vocabulary"],
            [{"term": "Claude Code", "sounds_like": ["клод код"]}, {"term": "GitHub"}],
        )
        self.assertEqual(
            sorted(self.preset["shortcuts"]),
            ["dictation_hotkey", "double_tap_lock", "shortcut_mode", "stop_hotkey"],
        )

    def test_a_listed_call_services_choice_goes_and_an_added_host_stays(self):
        # Always record for Zoom and Telemost goes; a host the owner added,
        # or Ask, which is the default, never does.
        fixture = json.loads(json.dumps(FIXTURE))
        fixture["meetings"]["providers"] = [
            {"key": "us.zoom.xos", "label": "Zoom", "policy": "always_record"},
            {"key": "telemost.yandex.ru", "label": "Yandex Telemost (web)", "policy": "always_record"},
            {"key": "meet.google.com", "label": "Google Meet", "policy": "ask"},
            {"key": "calls.example.com", "label": "Our calls", "policy": "always_record"},
        ]
        settings = export_preset.export(fixture)["settings"]
        policies = {key: value for key, value in settings.items() if key.startswith("meetings.providers.")}
        self.assertEqual(policies, {
            "meetings.providers.us.zoom.xos.policy": "always_record",
            "meetings.providers.telemost.yandex.ru.policy": "always_record",
        })
        self.assertNotIn("example.com", json.dumps(settings))

    def test_summaries_stay_home_while_a_writer_decides(self):
        fixture = json.loads(json.dumps(FIXTURE))
        fixture["meetings"]["summaries"] = "mac"
        self.assertNotIn("meetings.summaries", export_preset.export(fixture)["settings"])
        del fixture["meetings"]["notes"]["writer"]
        self.assertEqual(export_preset.export(fixture)["settings"]["meetings.summaries"], "mac")

    def test_every_kept_key_is_in_the_registry(self):
        keys = export_preset.registry()
        for key in self.preset["settings"]:
            if export_preset.provider_policy(key):
                continue
            if key != "dictation_processing.default_mode.cleanup":
                self.assertIn(key, keys)

    def test_the_owners_private_terms_stay_with_him(self):
        # His own apps' names, in any case and spacing, as an entry or a
        # plain term; a term that only holds the word is another term.
        self.assertIn("monki", export_preset.PRIVATE_TERMS)
        self.assertIn("dingdone", export_preset.PRIVATE_TERMS)
        for private in ("monki", "dingdone", "ding done", "ding-done"):
            self.assertNotIn(private, self.text.casefold())
        for heard in ("монки", "дингдан"):
            self.assertNotIn(heard, self.text)
        longer = dict(FIXTURE, vocabulary=["Monki Pro", "Monkit", "DingDone app", "Monkey"])
        kept = [term["term"] for term in export_preset.export(longer)["vocabulary"]]
        self.assertEqual(kept, ["Monki Pro", "Monkit", "DingDone app", "Monkey"])

    def test_a_renamed_key_goes_under_its_new_name_and_a_retired_one_stays(self):
        fixture = json.loads(json.dumps(FIXTURE))
        del fixture["meetings"]["enabled"]
        fixture["labs"].update(meetings=True, vocabulary_biasing=True, yolo_mode_seconds=2)
        keys = dict(export_preset.registry())
        keys.pop("labs.meetings", None)
        settings = export_preset.export(fixture, keys)["settings"]
        self.assertEqual(settings["meetings.enabled"], True)
        for retired in ("labs.meetings", "labs.vocabulary_biasing", "labs.yolo_mode_seconds"):
            self.assertNotIn(retired, settings)
        self.assertEqual(
            export_preset.left_behind(fixture, keys),
            ["labs.vocabulary_biasing", "labs.yolo_mode_seconds"],
        )
        # The new key, when the file has it, is the one that counts.
        fixture["meetings"]["enabled"] = False
        self.assertEqual(export_preset.export(fixture, keys)["settings"]["meetings.enabled"], False)

    def test_the_pasteable_list_is_the_presets_vocabulary(self):
        text = export_preset.pasteable(self.preset["vocabulary"])
        lines = [line for line in text.splitlines() if line and not line.startswith("#")]
        self.assertEqual(lines, ["Claude Code | клод код", "GitHub"])
        committed = json.loads((export_preset.ROOT / "presets/deniskey.json").read_text())
        self.assertEqual(
            export_preset.DEFAULT_LIST.read_text(),
            export_preset.pasteable(committed["vocabulary"]),
        )

    def test_the_committed_preset_is_clean(self):
        committed = export_preset.ROOT / "presets/deniskey.json"
        preset = json.loads(committed.read_text())
        keys = export_preset.registry()
        for part in ("settings", "shortcuts"):
            for key in preset[part]:
                if export_preset.provider_policy(key):
                    continue
                self.assertIsNone(export_preset.DENIED.search(key), key)
                if key == "dictation_processing.default_mode.cleanup":
                    continue
                self.assertIn(key, keys)
                self.assertEqual(export_preset.wanted(key, keys[key]), part, key)
        terms = [term["term"] for term in preset["vocabulary"]]
        self.assertEqual(len(terms), 91)
        for term in terms:
            self.assertFalse(export_preset.private(term), term)


if __name__ == "__main__":
    unittest.main()
