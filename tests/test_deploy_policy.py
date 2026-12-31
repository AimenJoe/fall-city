"""Offline fixtures for the Actions approval gate."""
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'tools'))
from deploy_policy import OWNER, REPO, approved, needs_approval, protected, shows, target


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

    def test_one_branch_owns_the_development_site(self):
        both = ['release/v0.1', 'release/v0.2', 'release/v0.3', 'release/next']
        owner = lambda tags, branches=both: [b for b in branches if shows(f'refs/heads/{b}', branches, tags)]
        self.assertEqual(owner(['v0.1.8']), ['release/v0.2'])
        self.assertEqual(owner(['v0.1.8', 'v0.2.0', 'dev']), ['release/v0.3'])
        # All shipped: patches of the latest version are what comes next.
        self.assertEqual(owner(['v0.1.8', 'v0.2.0', 'v0.3.1']), ['release/v0.3'])
        self.assertEqual(owner([], ['release/v0.10', 'release/v0.9']), ['release/v0.9'])
        self.assertEqual(owner([], ['release/next']), [])

    def run_policy(self, command, ref, event='push', gh='exit 1'):
        # The stub gh fails by default: whatever needs GitHub's answer must stop, not pass.
        with tempfile.TemporaryDirectory() as tmp:
            stub, out = Path(tmp, 'gh'), Path(tmp, 'out')
            stub.write_text(f'#!/bin/sh\n{gh}\n')
            stub.chmod(0o755)
            env = dict(os.environ, PATH=tmp + os.pathsep + os.environ['PATH'], GITHUB_REPOSITORY=REPO,
                       GITHUB_EVENT_NAME=event, GITHUB_REF=ref, GITHUB_OUTPUT=str(out), GITHUB_RUN_ID='1')
            script = Path(__file__).resolve().parents[1] / 'tools' / 'deploy_policy.py'
            code = subprocess.run([sys.executable, script, command], env=env, capture_output=True).returncode
            return code, out.read_text() if out.exists() else ''

    def test_development_is_ready_without_approval(self):
        ref = 'refs/heads/release/v0.3'
        gh = '''case "$2" in
*/tags/v) echo '[{"ref":"refs/tags/v0.2.0"}]' ;;
*) echo '[{"ref":"refs/heads/release/v0.2"},{"ref":"refs/heads/release/v0.3"}]' ;;
esac'''
        self.assertEqual(self.run_policy('preflight', ref, gh=gh), (0, 'ready=true\nenvironment=web-development\n'))
        old = self.run_policy('preflight', 'refs/heads/release/v0.2', gh=gh)
        self.assertEqual(old, (0, 'ready=false\nenvironment=web-development\n'))
        self.assertNotEqual(self.run_policy('preflight', ref)[0], 0)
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
