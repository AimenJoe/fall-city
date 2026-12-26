"""Offline fixtures for the Actions approval gate."""
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'tools'))
from deploy_policy import OWNER, REPO, approved, needs_approval, protected, target


class Gate(unittest.TestCase):
    def test_refs(self):
        self.assertEqual(target('refs/heads/main'), 'web-production')
        self.assertEqual(target('refs/heads/release/v0.1'), 'web-development')
        for ref in ('refs/tags/main', 'refs/heads/release/', 'refs/heads/feature', 'refs/pull/2/merge'):
            with self.assertRaises(ValueError):
                target(ref)

    def test_only_production_waits_for_owner(self):
        self.assertTrue(needs_approval('web-production'))
        self.assertFalse(needs_approval('web-development'))
        self.assertTrue(needs_approval('unknown'))

    def run_policy(self, command, ref, event='push'):
        # A stub gh that always fails: whatever needs GitHub's answer must stop, not pass.
        with tempfile.TemporaryDirectory() as tmp:
            gh, out = Path(tmp, 'gh'), Path(tmp, 'out')
            gh.write_text('#!/bin/sh\nexit 1\n')
            gh.chmod(0o755)
            env = dict(os.environ, PATH=tmp + os.pathsep + os.environ['PATH'], GITHUB_REPOSITORY=REPO,
                       GITHUB_EVENT_NAME=event, GITHUB_REF=ref, GITHUB_OUTPUT=str(out), GITHUB_RUN_ID='1')
            script = Path(__file__).resolve().parents[1] / 'tools' / 'deploy_policy.py'
            code = subprocess.run([sys.executable, script, command], env=env, capture_output=True).returncode
            return code, out.read_text() if out.exists() else ''

    def test_development_is_ready_without_approval(self):
        ref = 'refs/heads/release/v0.1'
        self.assertEqual(self.run_policy('preflight', ref), (0, 'ready=true\nenvironment=web-development\n'))
        self.assertEqual(self.run_policy('verify', ref)[0], 0)
        self.assertNotEqual(self.run_policy('preflight', ref, 'pull_request')[0], 0)

    def test_production_fails_closed(self):
        for command in ('preflight', 'verify'):
            code, out = self.run_policy(command, 'refs/heads/main')
            self.assertNotEqual(code, 0)
            self.assertNotIn('ready=true', out)

    def test_sole_owner(self):
        reviewers = []
        env = {'protection_rules': [], 'can_admins_bypass': False}
        self.assertFalse(protected(env))
        env['protection_rules'].append({'type': 'required_reviewers', 'reviewers': reviewers})
        reviewers.append({'type': 'User', 'reviewer': {'id': OWNER}})
        self.assertTrue(protected(env))
        self.assertFalse(protected(dict(env, can_admins_bypass=True)))
        reviewers.append({'type': 'User', 'reviewer': {'id': 11}})
        self.assertFalse(protected(env))
        reviewers.pop(0)
        self.assertFalse(protected(env))

    def test_matching_review(self):
        env = {'id': 100}
        review = {'environments': [env], 'state': 'approved', 'user': {'id': OWNER}}
        self.assertTrue(approved(env, [review]))
        self.assertFalse(approved(env, []))
        self.assertFalse(approved({'id': 101}, [review]))
        self.assertFalse(approved(env, [dict(review, state='rejected')]))
        self.assertFalse(approved(env, [dict(review, user={'id': 11})]))


if __name__ == '__main__':
    unittest.main()
