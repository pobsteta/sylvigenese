"""Tests de tools/ci/tests_hook.sh (mission 359) : dépôt git jetable et faux outils, sans réseau."""
import os
import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[3]
SYSTEM = ("bash", "env", "git", "grep", "mktemp", "rm", "tee", "timeout", "cat", "sleep", "sort")


@pytest.fixture
def repo(tmp_path):
    """Dépôt commité avec un test R et un test Python ; `bin/` est le seul PATH du script."""
    work, tools = tmp_path / "depot", tmp_path / "bin"
    tools.mkdir()
    for name in SYSTEM:
        (tools / name).symlink_to(shutil.which(name))
    for path in ("tools/ci/tests_hook.sh", "R/biomes.R", "R/tests/testthat/test-biomes.R",
                 "python/sylvigenese/post.py", "python/tests/test_post.py", "docs/note.md"):
        (work / path).parent.mkdir(parents=True, exist_ok=True)
        (work / path).write_text("x\n")
    shutil.copy(ROOT / "tools/ci/tests_hook.sh", work / "tools/ci/tests_hook.sh")
    for args in (["init", "-q"], ["add", "-A"],
                 ["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "t"]):
        subprocess.run(["git", *args], cwd=work, check=True)
    for name in ("Rscript", "python3"):
        stub(tools, name)
    return work


def stub(tools, name, body=""):
    """Faux outil : note son appel ; les vérifications de dépendances réussissent."""
    log = tools.parent / "appels"
    (tools / name).write_text(
        f'#!/bin/sh\ncase "$*" in *system.file*|"-c import"*) exit 0;; esac\n'
        f'echo "{name} $*" >> "{log}"\n{body}\n')
    (tools / name).chmod(0o755)


def hook(work, **extra):
    env = {"PATH": str(work.parent / "bin"), "HOME": str(work.parent), **extra}
    done = subprocess.run(["bash", "tools/ci/tests_hook.sh"], cwd=work, env=env,
                          capture_output=True, text=True, timeout=60)
    log = work.parent / "appels"
    return done.returncode, done.stdout + done.stderr, log.read_text() if log.exists() else ""


def touch(work, path):
    (work / path).parent.mkdir(parents=True, exist_ok=True)
    (work / path).write_text("modifié\n")


def test_r_touched_runs_its_testthat_file_only(repo):
    touch(repo, "R/biomes.R")
    code, _, calls = hook(repo)
    assert code == 0
    assert "R/tests/testthat/test-biomes.R" in calls
    assert "python3" not in calls


def test_python_touched_runs_its_pytest_file_only(repo):
    touch(repo, "python/sylvigenese/post.py")
    code, _, calls = hook(repo)
    assert code == 0
    assert "-m pytest" in calls and "python/tests/test_post.py" in calls
    assert "Rscript" not in calls


def test_documentation_only_runs_nothing(repo):
    touch(repo, "docs/note.md")
    touch(repo, "pilotage/journal.md")
    code, out, calls = hook(repo)
    assert code == 0 and calls == ""
    assert "documentation seule" in out


def test_missing_tool_is_said_and_not_red(repo):
    (repo.parent / "bin" / "Rscript").unlink()
    (repo.parent / "bin" / "python3").unlink()
    touch(repo, "R/biomes.R")
    touch(repo, "python/sylvigenese/post.py")
    touch(repo, "viewer-web/src/main.ts")
    code, out, _ = hook(repo)
    assert code == 0
    assert "non vérifié : tests R (Rscript absent" in out
    assert "non vérifié : pytest (python3 absent" in out
    assert "non vérifié : web" in out
    assert "documentation seule" not in out


def test_red_test_gives_non_zero_code(repo):
    stub(repo.parent / "bin", "Rscript", "exit 1")
    touch(repo, "R/biomes.R")
    code, out, _ = hook(repo)
    assert code == 1
    assert "ÉCHEC : testthat R/tests/testthat/test-biomes.R" in out


def test_file_without_quick_test_is_named(repo):
    touch(repo, "R/nouveau_module.R")
    code, out, calls = hook(repo)
    assert code == 0 and calls == ""
    assert "non couvert : R/nouveau_module.R" in out


def test_budget_exceeded_is_unchecked_not_red(repo):
    stub(repo.parent / "bin", "Rscript", "sleep 20")
    touch(repo, "R/biomes.R")
    code, out, _ = hook(repo, SYLVIGENESE_HOOK_BUDGET="1")
    assert code == 0
    assert "budget de 1 s" in out
