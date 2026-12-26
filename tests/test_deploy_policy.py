"""Offline fixtures for the Actions approval gate."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'tools'))
from deploy_policy import OWNER, approved, protected, target


class Gate(unittest.TestCase):
    def test_refs(self):
        self.assertEqual(target('refs/heads/main'), 'web-production')
        self.assertEqual(target('refs/heads/release/v0.1'), 'web-development')
        for ref in ('refs/tags/main', 'refs/heads/release/', 'refs/heads/feature', 'refs/pull/2/merge'):
            with self.assertRaises(ValueError):
                target(ref)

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
