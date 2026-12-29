package io.github.aimenjoe.dev.fallcityweb;

// 개발판 웹을 전체 화면 WebView 하나로 연다. 게임, 저장, 오프라인 실행은 웹 그대로이고 여기서는 웹이 못 하는 것만 맡는다.
//   패드: Android WebView는 Gamepad API에 패드를 넘기지 않는다. 여기서 받아 모으고 web/shell.js가 FallCityApp.pad()로 읽는다.
//   뒤로: 게임의 Esc 한 번으로 바꾼다. 앱은 홈이나 최근 앱에서 닫는다.
//   화면: 가로, 몰입 전체 화면, 화면 켜 둠.
// 까닭과 한계는 docs/decisions/0020-dev-apks.md.

import android.app.Activity;
import android.content.Intent;
import android.hardware.input.InputManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.util.Log;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.webkit.ConsoleMessage;
import android.webkit.JavascriptInterface;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.window.OnBackInvokedDispatcher;

public class MainActivity extends Activity implements InputManager.InputDeviceListener {
    static final String TAG = "FallCityWeb";
    // 빌드할 때 바꿀 수 있다: tools/android/webview_apk.sh의 WEB_URL.
    static final String URL = "https://dev--fall-city.netlify.app/";
    static final long RETRY_MS = 3000;

    final Handler ui = new Handler(Looper.getMainLooper());
    final Pad pad = new Pad();
    WebView web;
    InputManager inputs;
    boolean front, missed;
    long lastBack;

    /** 쓰기는 입력을 받는 스레드, 읽기는 JS 다리의 스레드라 함께 잠근다. */
    static final class Pad {
        int keys, tapped, hat;
        float lx, ly, rx, ry, lt, rt;
        boolean present;

        synchronized void key(int bit, boolean down) {
            present = true;
            if (down) {
                keys |= bit;
                tapped |= bit;
            } else {
                keys &= ~bit;
            }
        }

        synchronized void move(MotionEvent e) {
            present = true;
            lx = axis(e, MotionEvent.AXIS_X);
            ly = axis(e, MotionEvent.AXIS_Y);
            rx = axis(e, MotionEvent.AXIS_Z);
            ry = axis(e, MotionEvent.AXIS_RZ);
            lt = Math.max(e.getAxisValue(MotionEvent.AXIS_LTRIGGER), e.getAxisValue(MotionEvent.AXIS_BRAKE));
            rt = Math.max(e.getAxisValue(MotionEvent.AXIS_RTRIGGER), e.getAxisValue(MotionEvent.AXIS_GAS));
            float x = e.getAxisValue(MotionEvent.AXIS_HAT_X), y = e.getAxisValue(MotionEvent.AXIS_HAT_Y);
            hat = (y < -0.5f ? 1 << 12 : 0) | (y > 0.5f ? 1 << 13 : 0) | (x < -0.5f ? 1 << 14 : 0) | (x > 0.5f ? 1 << 15 : 0);
        }

        synchronized void release(boolean connected) {
            present = connected;
            keys = tapped = hat = 0;
            lx = ly = rx = ry = lt = rt = 0;
        }

        /** "버튼비트 왼X 왼Y 오른X 오른Y 왼트리거 오른트리거". 패드가 없으면 빈 글자. */
        synchronized String state() {
            if (!present) return "";
            // 웹은 프레임마다 읽는다. 그 사이에 눌렀다 뗀 버튼도 한 번은 보인다.
            int bits = keys | tapped | hat | (lt > 0.5f ? 1 << 6 : 0) | (rt > 0.5f ? 1 << 7 : 0);
            tapped = 0;
            return bits + " " + lx + " " + ly + " " + rx + " " + ry + " " + lt + " " + rt;
        }

        static float axis(MotionEvent e, int axis) {
            InputDevice d = e.getDevice();
            InputDevice.MotionRange r = d == null ? null : d.getMotionRange(axis, e.getSource());
            float v = e.getAxisValue(axis);
            return Math.abs(v) > (r == null ? 0 : r.getFlat()) ? v : 0;
        }
    }

    final class Bridge {
        @JavascriptInterface
        public String pad() {
            return pad.state();
        }
    }

    /** W3C 표준 배치의 버튼 번호. 모르는 키는 -1. */
    static int button(int key) {
        switch (key) {
            case KeyEvent.KEYCODE_BUTTON_A:
            case KeyEvent.KEYCODE_DPAD_CENTER: return 0;
            case KeyEvent.KEYCODE_BUTTON_B: return 1;
            case KeyEvent.KEYCODE_BUTTON_X: return 2;
            case KeyEvent.KEYCODE_BUTTON_Y: return 3;
            case KeyEvent.KEYCODE_BUTTON_L1: return 4;
            case KeyEvent.KEYCODE_BUTTON_R1: return 5;
            case KeyEvent.KEYCODE_BUTTON_L2: return 6;
            case KeyEvent.KEYCODE_BUTTON_R2: return 7;
            case KeyEvent.KEYCODE_BUTTON_SELECT:
            case KeyEvent.KEYCODE_BACK: return 8;
            case KeyEvent.KEYCODE_BUTTON_START:
            case KeyEvent.KEYCODE_MENU: return 9;
            case KeyEvent.KEYCODE_BUTTON_THUMBL: return 10;
            case KeyEvent.KEYCODE_BUTTON_THUMBR: return 11;
            case KeyEvent.KEYCODE_DPAD_UP: return 12;
            case KeyEvent.KEYCODE_DPAD_DOWN: return 13;
            case KeyEvent.KEYCODE_DPAD_LEFT: return 14;
            case KeyEvent.KEYCODE_DPAD_RIGHT: return 15;
            case KeyEvent.KEYCODE_BUTTON_MODE: return 16;
            default: return -1;
        }
    }

    static boolean has(int source, int kind) {
        return (source & kind) == kind;
    }

    static boolean fromPad(int source) {
        return has(source, InputDevice.SOURCE_GAMEPAD) || has(source, InputDevice.SOURCE_JOYSTICK);
    }

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        // 카메라 구멍 옆까지 그린다. 메뉴가 비켜 앉을 자리는 웹이 env(safe-area-inset-*)로 안다.
        if (Build.VERSION.SDK_INT >= 28) {
            getWindow().getAttributes().layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
        }
        WebView.setWebContentsDebuggingEnabled(true);
        web = new WebView(this);
        web.setBackgroundColor(0xff071621);
        web.setDefaultFocusHighlightEnabled(false);
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setMediaPlaybackRequiresUserGesture(false);
        s.setTextZoom(100);
        web.addJavascriptInterface(new Bridge(), "FallCityApp");
        web.setWebChromeClient(new WebChromeClient() {
            @Override
            public boolean onConsoleMessage(ConsoleMessage m) {
                Log.i(TAG, m.messageLevel() + " " + m.sourceId() + ":" + m.lineNumber() + " " + m.message());
                return true;
            }
        });
        web.setWebViewClient(new WebViewClient() {
            @Override
            public void onReceivedError(WebView view, WebResourceRequest req, WebResourceError err) {
                Log.w(TAG, err.getDescription() + " " + req.getUrl());
                // 한 번이라도 연 뒤에는 서비스 워커가 끊긴 망에서도 연다. 첫 실행만 여기로 온다.
                if (!req.isForMainFrame()) return;
                missed = true;
                ui.postDelayed(MainActivity.this::retry, RETRY_MS);
            }

            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest req) {
                Uri to = req.getUrl();
                if (Uri.parse(URL).getHost().equals(to.getHost())) return false;
                try {
                    startActivity(new Intent(Intent.ACTION_VIEW, to));
                } catch (RuntimeException e) {
                    Log.w(TAG, "no app opens " + to);
                }
                return true;
            }

            @Override
            public boolean onRenderProcessGone(WebView view, RenderProcessGoneDetail detail) {
                // 뒤에 내려가 있는 동안 메모리가 모자라 웹만 죽었다. 앱까지 죽지 않고 다시 연다.
                Log.w(TAG, "renderer gone, crashed=" + detail.didCrash());
                recreate();
                return true;
            }
        });
        setContentView(web);
        web.requestFocus();

        inputs = (InputManager) getSystemService(INPUT_SERVICE);
        inputs.registerInputDeviceListener(this, ui);
        countPads();
        // Android 16은 targetSdk 36인 앱에 뒤로를 콜백으로만 준다.
        if (Build.VERSION.SDK_INT >= 33) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_DEFAULT, this::back);
        }
        web.loadUrl(URL);
    }

    void retry() {
        if (!missed || !front) return;
        missed = false;
        web.loadUrl(URL);
    }

    @Override
    protected void onResume() {
        super.onResume();
        front = true;
        web.onResume();
        immersive();
        retry();
    }

    @Override
    protected void onPause() {
        front = false;
        web.onPause();
        countPads();
        super.onPause();
    }

    @Override
    protected void onDestroy() {
        ui.removeCallbacksAndMessages(null);
        inputs.unregisterInputDeviceListener(this);
        web.destroy();
        super.onDestroy();
    }

    @Override
    public void onWindowFocusChanged(boolean focus) {
        super.onWindowFocusChanged(focus);
        if (focus) immersive();
    }

    @SuppressWarnings("deprecation")
    void immersive() {
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            WindowInsetsController c = getWindow().getInsetsController();
            if (c == null) return;
            c.hide(WindowInsets.Type.systemBars());
            c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
        } else {
            getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
        }
    }

    void back() {
        // 콜백과 키로 두 번 오는 기기가 있어도 한 번만 보낸다.
        long now = SystemClock.uptimeMillis();
        if (now - lastBack < 200) return;
        lastBack = now;
        escape("keydown");
        // 규칙은 프레임마다 키를 읽는다. 누름과 뗌이 한 프레임에 겹치지 않게 벌린다.
        ui.postDelayed(() -> escape("keyup"), 60);
    }

    void escape(String kind) {
        web.evaluateJavascript("document.querySelector('canvas')?.dispatchEvent(new KeyboardEvent('" + kind
            + "',{key:'Escape',code:'Escape',bubbles:true}))", null);
    }

    @SuppressWarnings("deprecation")
    @Override
    public void onBackPressed() {
        back();
    }

    @Override
    public boolean dispatchKeyEvent(KeyEvent e) {
        int key = e.getKeyCode();
        // 패드 키는 삼킨다. WebView가 방향 패드를 화살표 키로, 시스템이 B를 뒤로로 한 번 더 넣지 않는다.
        if (fromPad(e.getSource()) || KeyEvent.isGamepadButton(key)) {
            int b = button(key);
            if (b >= 0 && e.getAction() != KeyEvent.ACTION_MULTIPLE && e.getRepeatCount() == 0) {
                pad.key(1 << b, e.getAction() == KeyEvent.ACTION_DOWN);
            }
            return b >= 0 || super.dispatchKeyEvent(e);
        }
        return super.dispatchKeyEvent(e);
    }

    @Override
    public boolean dispatchGenericMotionEvent(MotionEvent e) {
        // 삼키지 않으면 Android가 스틱을 방향 키로 바꿔 다시 넣는다.
        if (has(e.getSource(), InputDevice.SOURCE_JOYSTICK) && e.getAction() == MotionEvent.ACTION_MOVE) {
            pad.move(e);
            return true;
        }
        return super.dispatchGenericMotionEvent(e);
    }

    void countPads() {
        boolean any = false;
        for (int id : InputDevice.getDeviceIds()) {
            InputDevice d = InputDevice.getDevice(id);
            any |= d != null && !d.isVirtual() && fromPad(d.getSources());
        }
        pad.release(any);
    }

    @Override
    public void onInputDeviceAdded(int id) {
        countPads();
    }

    @Override
    public void onInputDeviceRemoved(int id) {
        countPads();
    }

    @Override
    public void onInputDeviceChanged(int id) {}
}
