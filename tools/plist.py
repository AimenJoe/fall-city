import sys,plistlib,tomllib
from pathlib import Path
pkg=tomllib.loads(Path('Cargo.toml').read_text())['package']
d=dict(CFBundleExecutable='fall_city',CFBundleIdentifier='io.github.aimenjoe.fallcity',CFBundleName='Fall City',CFBundlePackageType='APPL',CFBundleShortVersionString=pkg['version'],CFBundleVersion=str(pkg['metadata']['android']['version_code']))
if 'ios' in sys.argv:
 d.update(CFBundleSupportedPlatforms=['iPhoneOS'],LSRequiresIPhoneOS=True,UIDeviceFamily=[1,2],UIStatusBarHidden=True,UILaunchScreen={},UISupportedInterfaceOrientations=['UIInterfaceOrientationLandscapeLeft','UIInterfaceOrientationLandscapeRight'])
Path(sys.argv[1]).write_bytes(plistlib.dumps(d))
