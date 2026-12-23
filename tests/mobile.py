"""Run from the repo root with dist served on localhost:8382."""
import sys,runpy
sys.argv[1:]=['https://fall-city-playtest.netlify.app/' if 'live' in sys.argv else 'http://127.0.0.1:8382/','dev']+sys.argv[1:]
runpy.run_path('tests/release.py')
