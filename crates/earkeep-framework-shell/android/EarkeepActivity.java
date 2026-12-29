package com.earkeep.framework;

import android.animation.ValueAnimator;
import android.app.NativeActivity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.content.pm.PackageManager;
import android.graphics.Insets;
import android.graphics.PixelFormat;
import android.net.Uri;
import android.os.Bundle;
import android.text.InputType;
import android.util.Log;
import android.view.KeyEvent;
import android.view.SurfaceView;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;

/**
 * The part of the shell that only Java can do: text from the keyboard on the screen, what the system's bars cover, and
 * the clipboard and the browser. `src/android.rs` is the other side. Drawing and touches do not come through here.
 */
public final class EarkeepActivity extends NativeActivity {
    private static native void commit(int turn, String text);

    private static native void compose(int turn, String text);

    private static native void erase(int turn, int before, int after);

    private static native void cover(int top, int right, int bottom, int left, int keyboard);

    private static native void end();

    private Typing typing;
    /** Read on the thread of the app. */
    volatile EarkeepPages pages;

    @Override
    protected void onCreate(Bundle state) {
        // NativeActivity loads the library too, but not in a way that finds the native methods above.
        System.loadLibrary(libraryName());
        super.onCreate(state);
        getWindow().setDecorFitsSystemWindows(false);
        // NativeActivity takes the surface of the window, and views are then not drawn. The app draws on one of its own
        // over them instead, so that pages of the web can be seen through it. NativeActivity still tells the app of it.
        getWindow().takeSurface(null);
        getWindow().setFormat(PixelFormat.RGBA_8888);
        pages = new EarkeepPages(this);
        ViewGroup.LayoutParams all =
            new ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT);
        addContentView(pages, all);
        SurfaceView surface = new SurfaceView(this);
        surface.setZOrderOnTop(true);
        surface.getHolder().setFormat(PixelFormat.RGBA_8888);
        surface.getHolder().addCallback(this);
        addContentView(surface, all);
        typing = new Typing();
        addContentView(typing, new ViewGroup.LayoutParams(1, 1));
        getWindow().getDecorView().setOnApplyWindowInsetsListener((view, insets) -> {
            Insets bars = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            int keyboard = insets.getInsets(WindowInsets.Type.ime()).bottom;
            cover(bars.top, bars.right, bars.bottom, bars.left, keyboard);
            return insets;
        });
    }

    @Override
    protected void onDestroy() {
        // The app ends its views and services before NativeActivity waits for its thread.
        end();
        super.onDestroy();
    }

    private String libraryName() {
        try {
            ActivityInfo info = getPackageManager().getActivityInfo(getComponentName(), PackageManager.GET_META_DATA);
            return info.metaData.getString("android.app.lib_name");
        } catch (PackageManager.NameNotFoundException e) {
            throw new IllegalStateException(e);
        }
    }

    // Called from Rust, on the thread of the app.

    void type(int turn, boolean isOn, boolean isSecret, boolean isMultiline) {
        runOnUiThread(() -> {
            InputMethodManager keyboard = getSystemService(InputMethodManager.class);
            typing.turn = turn;
            if (isOn) {
                typing.isSecret = isSecret;
                typing.isMultiline = isMultiline;
                typing.requestFocus();
                keyboard.restartInput(typing);
                keyboard.showSoftInput(typing, 0);
            } else {
                keyboard.hideSoftInputFromWindow(typing.getWindowToken(), 0);
                typing.clearFocus();
            }
        });
    }

    /** Dark icons in the system's bars for a light page, and the other way around. */
    void light(boolean isLight) {
        runOnUiThread(() -> {
            int both = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
            getWindow().getInsetsController().setSystemBarsAppearance(isLight ? both : 0, both);
        });
    }

    void copy(String text) {
        getSystemService(ClipboardManager.class).setPrimaryClip(ClipData.newPlainText("", text));
    }

    void open(String url) {
        try {
            startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
        } catch (RuntimeException e) {
            // What the address has in it may be private, and so may be what the exception says.
            Log.w("earkeep", "An address cannot be opened: " + e.getClass().getSimpleName());
        }
    }

    String paste() {
        ClipData clip = getSystemService(ClipboardManager.class).getPrimaryClip();
        return clip == null || clip.getItemCount() == 0 ? null : clip.getItemAt(0).coerceToText(this).toString();
    }

    boolean isStill() {
        return !ValueAnimator.areAnimatorsEnabled();
    }

    /** What the keyboard writes to. It shows nothing: the field on the page does. */
    private final class Typing extends View {
        int turn;
        boolean isSecret;
        boolean isMultiline;

        Typing() {
            super(EarkeepActivity.this);
            setFocusable(true);
            setFocusableInTouchMode(true);
            setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        }

        @Override
        public boolean onCheckIsTextEditor() {
            return true;
        }

        @Override
        public InputConnection onCreateInputConnection(EditorInfo info) {
            info.inputType = InputType.TYPE_CLASS_TEXT;
            if (isSecret) {
                info.inputType |= InputType.TYPE_TEXT_VARIATION_PASSWORD;
            } else {
                info.inputType |= InputType.TYPE_TEXT_FLAG_CAP_SENTENCES;
            }
            if (isMultiline) {
                info.inputType |= InputType.TYPE_TEXT_FLAG_MULTI_LINE;
            }
            info.imeOptions = EditorInfo.IME_FLAG_NO_FULLSCREEN | EditorInfo.IME_FLAG_NO_EXTRACT_UI
                | (isMultiline ? EditorInfo.IME_ACTION_NONE : EditorInfo.IME_ACTION_DONE);
            return new Connection(this, turn);
        }
    }

    private static final class Connection extends BaseInputConnection {
        /** What the keyboard may still change. */
        private String composed = "";
        /** What it says late, after the keyboard writes elsewhere, is not for the input there. */
        private final int turn;

        Connection(View view, int turn) {
            super(view, false);
            this.turn = turn;
        }

        @Override
        public boolean commitText(CharSequence text, int caret) {
            composed = "";
            // A line break is the key, which also sends a form.
            if (text.toString().equals("\n")) {
                compose(turn, "");
                return enter();
            }
            commit(turn, text.toString());
            return true;
        }

        @Override
        public boolean setComposingText(CharSequence text, int caret) {
            composed = text.toString();
            compose(turn, composed);
            return true;
        }

        @Override
        public boolean finishComposingText() {
            if (!composed.isEmpty()) {
                commit(turn, composed);
                composed = "";
            }
            return true;
        }

        @Override
        public boolean setComposingRegion(int start, int end) {
            // It does not know the text around the caret, so it cannot take a part of that back.
            return false;
        }

        @Override
        public boolean deleteSurroundingText(int before, int after) {
            erase(turn, before, after);
            return true;
        }

        @Override
        public boolean deleteSurroundingTextInCodePoints(int before, int after) {
            erase(turn, before, after);
            return true;
        }

        @Override
        public boolean performEditorAction(int action) {
            finishComposingText();
            return enter();
        }

        private boolean enter() {
            sendKeyEvent(new KeyEvent(KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_ENTER));
            sendKeyEvent(new KeyEvent(KeyEvent.ACTION_UP, KeyEvent.KEYCODE_ENTER));
            return true;
        }

        @Override
        public void closeConnection() {
            finishComposingText();
            super.closeConnection();
        }
    }
}
