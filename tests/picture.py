"""A failure leaves the screens it stopped on, so a run on another machine can still be read."""
from contextlib import contextmanager


@contextmanager
def picture(name):
    """Hands out `watch`; pass the browser through it once it is open."""
    browsers = []

    def watch(browser):
        browsers.append(browser)
        return browser

    try:
        yield watch
    except BaseException:
        pages = [p for b in browsers for c in b.contexts for p in c.pages]
        for i, page in enumerate(pages):
            path = f'tests/failed-{name}-{i}.png'
            try:
                page.screenshot(path=path, timeout=10000)
                print('stopped here:', path, flush=True)
            except Exception as e:
                # The picture never hides the failure itself.
                print('no picture:', path, str(e).splitlines()[0], flush=True)
        raise
