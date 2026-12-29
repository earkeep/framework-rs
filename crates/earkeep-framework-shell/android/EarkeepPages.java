package com.earkeep.framework;

import android.annotation.SuppressLint;
import android.graphics.Bitmap;
import android.net.Uri;
import android.net.http.SslError;
import android.os.Message;
import android.os.SystemClock;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewGroup;
import android.webkit.JavascriptInterface;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.SslErrorHandler;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import java.util.HashMap;
import java.util.Map;
import java.util.TreeMap;

/**
 * Pages of the web, under the picture of the app, which has a hole where each is seen. `src/web/android.rs` is the
 * other side, and calls the methods without a modifier on the thread of the app.
 */
final class EarkeepPages extends FrameLayout {
    private static native void is(long page, String url, String title, boolean isLoading, boolean back, boolean forward);

    private static native void failed(long page, String why);

    private static native void sent(long page, String text);

    /** Whether it may go there. The answer is `go`, or nothing. */
    private static native void may(long page, String url);

    private static native void elsewhere(String url);

    private final EarkeepActivity activity;
    private final Map<Long, Page> pages = new HashMap<>();

    EarkeepPages(EarkeepActivity activity) {
        super(activity);
        this.activity = activity;
    }

    void make(long id, boolean isChoosy, boolean takesMessages) {
        activity.runOnUiThread(() -> pages.put(id, new Page(id, isChoosy, takesMessages)));
    }

    void put(long id, int x, int y, int width, int height) {
        with(id, page -> {
            LayoutParams place = new LayoutParams(width, height);
            place.leftMargin = x;
            place.topMargin = y;
            page.view.setLayoutParams(place);
            page.view.setVisibility(View.VISIBLE);
        });
    }

    void hide(long id) {
        with(id, page -> page.view.setVisibility(View.INVISIBLE));
    }

    void close(long id) {
        with(id, page -> {
            pages.remove(id);
            page.close();
        });
    }

    void go(long id, String url) {
        with(id, page -> page.view.loadUrl(url));
    }

    void write(long id, String html) {
        with(id, page -> page.view.loadDataWithBaseURL(null, html, "text/html", "utf-8", null));
    }

    void run(long id, String script) {
        with(id, page -> page.view.evaluateJavascript(script, null));
    }

    /** `back`, `forward`, `reload` or `stop`. */
    void turn(long id, String what) {
        with(id, page -> {
            switch (what) {
                case "back" -> page.view.goBack();
                case "forward" -> page.view.goForward();
                case "reload" -> page.view.reload();
                default -> page.view.stopLoading();
            }
        });
    }

    void focus(long id, boolean isOn) {
        with(id, page -> {
            if (isOn) {
                page.view.requestFocus();
            } else {
                page.view.clearFocus();
            }
        });
    }

    /** `phase` is 0 for a finger that comes, 1 for one that moves, 2 for one that goes, and 3 if all are taken away. */
    void touch(long id, int finger, int phase, float x, float y) {
        with(id, page -> page.touch(finger, phase, x, y));
    }

    void key(long id, int code, boolean isDown, int meta) {
        long now = SystemClock.uptimeMillis();
        int action = isDown ? KeyEvent.ACTION_DOWN : KeyEvent.ACTION_UP;
        with(id, page -> page.view.dispatchKeyEvent(new KeyEvent(now, now, action, code, 0, meta)));
    }

    private interface Use {
        void with(Page page);
    }

    private void with(long id, Use use) {
        activity.runOnUiThread(() -> {
            Page page = pages.get(id);
            if (page != null) {
                use.with(page);
            }
        });
    }

    private static boolean isElsewhere(String url) {
        String scheme = Uri.parse(url).getScheme();
        return !("http".equalsIgnoreCase(scheme) || "https".equalsIgnoreCase(scheme) || "about".equalsIgnoreCase(scheme)
            || "data".equalsIgnoreCase(scheme) || "blob".equalsIgnoreCase(scheme));
    }

    private final class Page {
        final long id;
        final boolean isChoosy;
        final boolean takesMessages;
        /** The fingers that are down, and where. */
        private final TreeMap<Integer, float[]> fingers = new TreeMap<>();
        private long since;
        private boolean isLoading;
        WebView view;

        Page(long id, boolean isChoosy, boolean takesMessages) {
            this.id = id;
            this.isChoosy = isChoosy;
            this.takesMessages = takesMessages;
            open();
        }

        @SuppressLint("SetJavaScriptEnabled")
        private void open() {
            view = new WebView(activity);
            WebSettings settings = view.getSettings();
            settings.setJavaScriptEnabled(true);
            settings.setDomStorageEnabled(true);
            settings.setUseWideViewPort(true);
            settings.setLoadWithOverviewMode(true);
            settings.setBuiltInZoomControls(true);
            settings.setDisplayZoomControls(false);
            settings.setAllowFileAccess(false);
            settings.setAllowContentAccess(false);
            settings.setSupportMultipleWindows(true);
            if (takesMessages) {
                view.addJavascriptInterface(new Mail(id), "earkeep");
            }
            view.setWebViewClient(new Client());
            view.setWebChromeClient(new Chrome());
            // `put` says where it is.
            view.setVisibility(View.INVISIBLE);
            addView(view, new LayoutParams(1, 1));
        }

        void close() {
            removeView(view);
            view.destroy();
        }

        void say() {
            String url = view.getUrl();
            boolean isOwn = url == null || url.equals("about:blank") || url.startsWith("data:");
            String title = view.getTitle();
            // A page without a title has its address there.
            boolean hasTitle = title != null && !title.equals(url) && !title.equals("about:blank");
            is(id, isOwn ? "" : url, hasTitle ? title : "", isLoading, view.canGoBack(), view.canGoForward());
        }

        void touch(int finger, int phase, float x, float y) {
            long now = SystemClock.uptimeMillis();
            if (phase == 0) {
                if (fingers.isEmpty()) {
                    since = now;
                }
                fingers.put(finger, new float[] {x, y});
            } else if (!fingers.containsKey(finger)) {
                return;
            }
            fingers.put(finger, new float[] {x, y});
            int count = fingers.size();
            MotionEvent.PointerProperties[] who = new MotionEvent.PointerProperties[count];
            MotionEvent.PointerCoords[] where = new MotionEvent.PointerCoords[count];
            int index = 0;
            int at = 0;
            for (Map.Entry<Integer, float[]> entry : fingers.entrySet()) {
                who[index] = new MotionEvent.PointerProperties();
                who[index].id = entry.getKey();
                who[index].toolType = MotionEvent.TOOL_TYPE_FINGER;
                where[index] = new MotionEvent.PointerCoords();
                where[index].x = entry.getValue()[0];
                where[index].y = entry.getValue()[1];
                where[index].pressure = 1;
                where[index].size = 1;
                at = entry.getKey() == finger ? index : at;
                index++;
            }
            int action = switch (phase) {
                case 0 -> count == 1 ? MotionEvent.ACTION_DOWN : MotionEvent.ACTION_POINTER_DOWN;
                case 1 -> MotionEvent.ACTION_MOVE;
                case 2 -> count == 1 ? MotionEvent.ACTION_UP : MotionEvent.ACTION_POINTER_UP;
                default -> MotionEvent.ACTION_CANCEL;
            };
            if (action == MotionEvent.ACTION_POINTER_DOWN || action == MotionEvent.ACTION_POINTER_UP) {
                action |= at << MotionEvent.ACTION_POINTER_INDEX_SHIFT;
            }
            MotionEvent event = MotionEvent.obtain(since, now, action, count, who, where, 0, 0, 1, 1, 0, 0,
                InputDevice.SOURCE_TOUCHSCREEN, 0);
            view.dispatchTouchEvent(event);
            event.recycle();
            if (phase == 2) {
                fingers.remove(finger);
            } else if (phase == 3) {
                fingers.clear();
            }
        }

        private final class Client extends WebViewClient {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                String url = request.getUrl().toString();
                if (isElsewhere(url)) {
                    elsewhere(url);
                    return true;
                }
                if (isChoosy && request.isForMainFrame()) {
                    may(id, url);
                    return true;
                }
                return false;
            }

            @Override
            public void onPageStarted(WebView view, String url, Bitmap icon) {
                isLoading = true;
                say();
            }

            @Override
            public void onPageFinished(WebView view, String url) {
                isLoading = false;
                say();
            }

            @Override
            public void doUpdateVisitedHistory(WebView view, String url, boolean isReload) {
                say();
            }

            @Override
            public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
                if (request.isForMainFrame()) {
                    // The page says that it has finished before this is read, and that takes no error away.
                    isLoading = false;
                    say();
                    failed(id, error.getDescription().toString());
                }
            }

            @Override
            public void onReceivedSslError(WebView view, SslErrorHandler handler, SslError error) {
                handler.cancel();
                if (error.getUrl().equals(view.getUrl())) {
                    failed(id, "The connection is not safe");
                }
            }

            @Override
            public boolean onRenderProcessGone(WebView gone, RenderProcessGoneDetail detail) {
                // The app would end with it.
                ViewGroup.LayoutParams place = gone.getLayoutParams();
                String url = gone.getUrl();
                int seen = gone.getVisibility();
                close();
                open();
                view.setLayoutParams(place);
                view.setVisibility(seen);
                if (url != null) {
                    view.loadUrl(url);
                }
                return true;
            }
        }

        private final class Chrome extends WebChromeClient {
            @Override
            public void onReceivedTitle(WebView view, String title) {
                say();
            }

            /** A link that wants a window of its own. Only another page is told where it goes. */
            @Override
            public boolean onCreateWindow(WebView view, boolean isDialog, boolean isByPerson, Message result) {
                if (!isByPerson) {
                    return false;
                }
                WebView other = new WebView(activity);
                other.setWebViewClient(new WebViewClient() {
                    @Override
                    public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                        elsewhere(request.getUrl().toString());
                        activity.getMainExecutor().execute(other::destroy);
                        return true;
                    }
                });
                ((WebView.WebViewTransport) result.obj).setWebView(other);
                result.sendToTarget();
                return true;
            }
        }
    }

    /** What scripts of the page call. It has nothing else that they could get at. */
    private static final class Mail {
        private final long id;

        Mail(long id) {
            this.id = id;
        }

        @JavascriptInterface
        public void send(String text) {
            sent(id, text);
        }
    }
}
