"""Read-only checks for the Fall City Web workflow. No deployment credentials."""
import json
import os
import subprocess
import sys

OWNER = 8773979  # AimenJoe
REPO = 'AimenJoe/fall-city'


def target(ref):
    if ref == 'refs/heads/main':
        return 'web-production'
    if ref.startswith('refs/heads/release/') and ref != 'refs/heads/release/':
        return 'web-development'
    raise ValueError('Unsupported deployment ref')


def needs_approval(name):
    # The development site publishes once `check` passes. Its branch filter still limits who can read the token.
    return name != 'web-development'


def protected(env):
    rules = [rule for rule in env['protection_rules'] if rule['type'] == 'required_reviewers']
    if len(rules) != 1 or env.get('can_admins_bypass', True):
        return False
    reviewers = rules[0]['reviewers']
    return (len(reviewers) == 1 and reviewers[0]['type'] == 'User'
            and reviewers[0]['reviewer']['id'] == OWNER)


def approved(env, reviews):
    matches = [r for r in reviews if any(e['id'] == env['id'] for e in r['environments'])]
    return bool(matches) and all(r['state'].lower() == 'approved' and r['user']['id'] == OWNER
                                 for r in matches)


def read(path):
    return json.loads(subprocess.check_output(['gh', 'api', f'repos/{REPO}/{path}']))


if __name__ == '__main__':
    if os.environ['GITHUB_REPOSITORY'] != REPO or os.environ['GITHUB_EVENT_NAME'] not in ('push', 'workflow_dispatch'):
        sys.exit('Unexpected repository or event')
    name = target(os.environ['GITHUB_REF'])
    gated = needs_approval(name)
    env = read(f'environments/{name}') if gated else None
    ready = not gated or protected(env)
    if sys.argv[1:] == ['preflight']:
        if not ready:
            print(f'::warning::{name} requires AimenJoe as sole reviewer and admin bypass disabled. Deployment skipped.')
        with open(os.environ['GITHUB_OUTPUT'], 'a') as out:
            print(f'ready={str(ready).lower()}', file=out)
            print(f'environment={name}', file=out)
    elif sys.argv[1:] == ['verify']:
        if gated and not (ready and approved(env, read(f"actions/runs/{int(os.environ['GITHUB_RUN_ID'])}/approvals"))):
            sys.exit('No matching owner approval for this run and environment')
    else:
        sys.exit('Expected preflight or verify')
