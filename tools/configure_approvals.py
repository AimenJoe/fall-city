"""Provision only AimenJoe/fall-city. Read-only unless --apply is passed.
Run with an owner-authenticated GitHub CLI. Never reads or writes secrets.
"""
import argparse
import json
from pathlib import Path
import subprocess
import sys

BASE = 'repos/AimenJoe/fall-city'
OWNER = 8773979
RULES = Path(__file__).resolve().parents[1] / '.github' / 'rulesets'


def api(path, method='GET', data=None):
    args = ['gh', 'api', '--hostname', 'github.com', '-X', method, path]
    if data is not None:
        args += ['--input', '-']
    return json.loads(subprocess.check_output(
        args, input=None if data is None else json.dumps(data).encode()))


def require(ok, reason):
    if not ok:
        sys.exit(reason)


def environment(name, branch, approval, apply):
    path = BASE + '/environments/' + name
    env = api(path)
    reviewers = [{'type': 'User', 'id': OWNER}] if approval else []
    custom = {'protected_branches': False, 'custom_branch_policies': True}
    rules = env['protection_rules']
    if not rules and env['deployment_branch_policy'] is None:
        if not apply:
            print(name, 'MISSING branch filter' + (' and owner approval' if approval else ''))
            return False
        env = api(path, 'PUT', dict(reviewers=reviewers, prevent_self_review=False,
                                    deployment_branch_policy=custom))
    policy = [r for r in env['protection_rules'] if r['type'] == 'required_reviewers']
    require(env['deployment_branch_policy'] == custom, name + ': different settings, refusing to overwrite')
    if approval:
        require(len(policy) == 1 and not policy[0]['prevent_self_review'] and
                [{'type': r['type'], 'id': r['reviewer']['id']} for r in policy[0]['reviewers']] == reviewers,
                name + ': different settings, refusing to overwrite')
    filters = path + '/deployment-branch-policies'
    existing = api(filters)
    if existing['total_count'] == 0 and apply:
        api(filters, 'POST', dict(type='branch', name=branch))
        existing = api(filters)
    ok = existing['total_count'] == 1 and [(b['type'], b['name']) for b in existing['branch_policies']] == [('branch', branch)]
    print(name, 'owner reviewer' if approval else 'no approval needed', 'branch OK' if ok else 'check branch filter', branch)
    if not approval and policy:
        print(name, 'uncheck Required reviewers in Settings, every development deploy waits until then')
        return False
    if approval and env.get('can_admins_bypass', True):
        print(name, 'uncheck Allow administrators to bypass configured protection rules in Settings')
        return False
    return ok


def ruleset(file, apply):
    wanted = json.loads((RULES / file).read_text())
    path = BASE + '/rulesets'
    matches = [r for r in api(path+'?per_page=100') if r['name'] == wanted['name']]
    if not matches and apply:
        matches = [api(path, 'POST', wanted)]
    if not matches:
        print(file, 'MISSING')
        return False
    require(len(matches) == 1, 'Duplicate ruleset, review manually')
    actual = api(path + '/' + str(matches[0]['id']))
    def normalized(obj):
        return {**{k: obj[k] for k in ('name','enforcement','target','conditions')},
                **{k: sorted(json.dumps(v, sort_keys=True) for v in obj[k]) for k in ('rules','bypass_actors')}}
    ok = normalized(actual) == normalized(wanted)
    print(file, 'OK' if ok else 'different, left unchanged')
    return ok


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--apply', action='store_true')
    apply = parser.parse_args().apply
    if apply:
        require(api('user')['id'] == OWNER and api(BASE)['owner']['id'] == OWNER,
                'Expected AimenJoe on github.com')
    results = [environment('web-production', 'main', True, apply),
               environment('web-development', 'release/**', False, apply),
               ruleset('main.json', apply), ruleset('release.json', apply)]
    sys.exit(0 if all(results) else 1)
