"""Read-only checks for the Fall City Web workflow. No deployment credentials."""
import json
import os
import re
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


def shows(ref, branches, tags):
    """Whether this release branch owns the single development slot (docs/decisions/0021).

    It belongs to the earliest version that has not shipped yet; once all have shipped, to the latest."""
    line = lambda name: tuple(map(int, m.groups())) if (m := re.fullmatch(r'release/v(\d+)\.(\d+)', name)) else None
    lines = sorted(filter(None, map(line, branches)))
    shipped = {tuple(map(int, m.groups())) for t in tags if (m := re.fullmatch(r'v(\d+)\.(\d+)\.\d+', t))}
    waiting = [v for v in lines if v not in shipped]
    owner = waiting[0] if waiting else lines[-1] if lines else None
    return owner is not None and line(ref.removeprefix('refs/heads/')) == owner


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


def names(kind, prefix):
    refs = read(f'git/matching-refs/{kind}/{prefix}')
    return [r['ref'].removeprefix(f'refs/{kind}/') for r in refs]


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
        if not gated:
            ready = shows(os.environ['GITHUB_REF'], names('heads', 'release/'), names('tags', 'v'))
            if not ready:
                print('::notice::Another release branch owns the development site. Checked only.')
        elif not ready:
            print(f'::warning::{name} requires AimenJoe as sole reviewer and admin bypass disabled. Deployment skipped.')
        with open(os.environ['GITHUB_OUTPUT'], 'a') as out:
            print(f'ready={str(ready).lower()}', file=out)
            print(f'environment={name}', file=out)
    elif sys.argv[1:] == ['verify']:
        if gated and not (ready and approved(env, read(f"actions/runs/{int(os.environ['GITHUB_RUN_ID'])}/approvals"))):
            sys.exit('No matching owner approval for this run and environment')
    else:
        sys.exit('Expected preflight or verify')
