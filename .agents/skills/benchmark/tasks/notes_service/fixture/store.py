"""The notes data file.

The service reads and writes the data file only through NoteStore. The file holds
{"notes": [...]}, each note {"id": int, "text": str, "tags": [str]}, and is
replaced in one step on every change, so a crash never leaves half a file.
"""

import json
import os
import tempfile
import threading


def by_id(notes):
    return sorted(notes, key=lambda note: note["id"])


class NoteStore:
    def __init__(self, path):
        self.path = path
        self.lock = threading.Lock()
        self.notes = self._load()

    def _load(self):
        if not os.path.exists(self.path):
            return []
        with open(self.path, encoding="utf-8") as f:
            return json.load(f)["notes"]

    def _save(self):
        folder = os.path.dirname(os.path.abspath(self.path))
        os.makedirs(folder, exist_ok=True)
        handle, temporary = tempfile.mkstemp(dir=folder, prefix=".notes-", suffix=".json")
        with os.fdopen(handle, "w", encoding="utf-8") as f:
            json.dump({"notes": self.notes}, f, indent=2, ensure_ascii=False)
            f.write("\n")
        os.replace(temporary, self.path)

    def add(self, text, tags):
        """Stores a new note and returns it. Ids start at 1 and are never reused."""
        with self.lock:
            note_id = max((note["id"] for note in self.notes), default=0) + 1
            note = {"id": note_id, "text": text, "tags": tags}
            self.notes.append(note)
            self._save()
            return note

    def get(self, note_id):
        with self.lock:
            for note in self.notes:
                if note["id"] == note_id:
                    return note
            return None

    def all(self):
        with self.lock:
            return by_id(self.notes)

    def with_tag(self, tag):
        with self.lock:
            return by_id([note for note in self.notes if tag in note["tags"]])
