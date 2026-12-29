package com.earkeep.framework;

import android.animation.ValueAnimator;
import android.app.NativeActivity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.content.pm.PackageManager;
import android.content.res.Configuration;
import android.graphics.Insets;
import android.graphics.PixelFormat;
import android.graphics.Rect;
import android.net.Uri;
import android.os.Bundle;
import android.text.Editable;
import android.text.InputType;
import android.text.Selection;
import android.text.SpannableStringBuilder;
import android.text.method.BaseKeyListener;
import android.util.DisplayMetrics;
import android.util.Log;
import android.util.TypedValue;
import android.view.ActionMode;
import android.view.KeyEvent;
import android.view.Menu;
import android.view.MenuItem;
import android.view.SurfaceView;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.WindowInsetsAnimation;
import android.view.WindowInsetsController;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.ExtractedText;
import android.view.inputmethod.ExtractedTextRequest;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;

import java.util.Arrays;
import java.util.List;

/**
 * The part of the shell that only Java can do: text from the keyboard on the screen, what the system's bars cover, and
 * the clipboard and the browser. `src/android.rs` is the other side. Drawing and touches do not come through here.
 */
public final class EarkeepActivity extends NativeActivity {
    private static native void commit(int turn, String text);

    private static native void compose(int turn, String text);

    /** The whole text of an input, with the selection and what is being composed in it. */
    private static native void typed(int turn, int told, String text, int start, int end, int from, int to);

    private static native void key(int turn, String key);

    private static native void scale(float text);

    private static native void erase(int turn, int before, int after, boolean inUtf16);

    private static native void cover(int top, int right, int bottom, int left, int keyboard);

    /** The activity is there, with all that the app asks it for. */
    private static native void begin(EarkeepActivity activity);

    private static native void show();

    /** Cut, copy, paste or select all, from 0. */
    private static native void menu(int item);

    /** Returns when the app has saved what it saves. */
    private static native void hide();

    private static native void dark(boolean isDark);

    /** Returns when the app has decided to go on without a window, and not before it has ended otherwise. */
    private static native void end();

    /** Android may make the next one before it destroys the last. */
    private static EarkeepActivity current;

    private static final BaseKeyListener ERASER = new BaseKeyListener() {
        @Override
        public int getInputType() {
            return InputType.TYPE_CLASS_TEXT;
        }
    };

    private Typing typing;
    /** Read on the thread of the app. */
    volatile EarkeepPages pages;

    /** The keyboard comes or goes, and the page follows it. */
    private boolean isSliding;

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
        tellSettings();
        current = this;
        begin(this);
        View whole = getWindow().getDecorView();
        whole.setOnApplyWindowInsetsListener((view, insets) -> {
            // Where the keyboard will be is said before it goes there.
            if (!isSliding) {
                cover(insets);
            }
            return insets;
        });
        whole.setWindowInsetsAnimationCallback(
            new WindowInsetsAnimation.Callback(WindowInsetsAnimation.Callback.DISPATCH_MODE_STOP) {
                private boolean isKeyboard(WindowInsetsAnimation animation) {
                    return (animation.getTypeMask() & WindowInsets.Type.ime()) != 0;
                }

                @Override
                public void onPrepare(WindowInsetsAnimation animation) {
                    isSliding |= isKeyboard(animation);
                }

                @Override
                public WindowInsets onProgress(WindowInsets insets, List<WindowInsetsAnimation> running) {
                    if (isSliding) {
                        cover(insets);
                    }
                    return insets;
                }

                @Override
                public void onEnd(WindowInsetsAnimation animation) {
                    if (isKeyboard(animation)) {
                        isSliding = false;
                        WindowInsets insets = whole.getRootWindowInsets();
                        if (insets != null) {
                            cover(insets);
                        }
                    }
                }
            });
    }

    private void cover(WindowInsets insets) {
        Insets bars = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
        int keyboard = insets.getInsets(WindowInsets.Type.ime()).bottom;
        cover(bars.top, bars.right, bars.bottom, bars.left, keyboard);
    }

    /** How large the person wants text, and whether dark. Android makes large text grow less, so this is about reading. */
    private void tellSettings() {
        DisplayMetrics screen = getResources().getDisplayMetrics();
        float usual = 14;
        scale(TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, usual, screen) / (usual * screen.density));
        int night = getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK;
        dark(night == Configuration.UI_MODE_NIGHT_YES);
    }

    @Override
    public void onConfigurationChanged(Configuration now) {
        super.onConfigurationChanged(now);
        tellSettings();
    }

    @Override
    protected void onStart() {
        super.onStart();
        show();
    }

    @Override
    protected void onStop() {
        if (current == this) {
            hide();
        }
        super.onStop();
    }

    @Override
    protected void onDestroy() {
        if (current == this) {
            current = null;
            end();
        }
        super.onDestroy();
        // android-activity keeps the first one as long as the app runs, and need not keep what was in it.
        pages.removeAllViews();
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

    /** Shows the keyboard, or hides it. {@code text} is `null` for what is no input. */
    void type(int turn, boolean isOn, int inputType, int action, String text, int start, int end) {
        runOnUiThread(() -> {
            InputMethodManager keyboard = getSystemService(InputMethodManager.class);
            typing.turn = turn;
            typing.held = isOn && text != null ? new Held(turn, text, start, end) : null;
            if (isOn) {
                typing.inputType = inputType;
                typing.action = action;
                typing.setFocusableInTouchMode(true);
                typing.requestFocus();
                keyboard.restartInput(typing);
                keyboard.showSoftInput(typing, 0);
            } else {
                keyboard.hideSoftInputFromWindow(typing.getWindowToken(), 0);
                typing.setFocusable(false);
            }
        });
    }

    /** The page has another text than the keyboard, or its caret elsewhere. It had heard `told` of what was told. */
    void hold(int turn, int told, String text, int start, int end) {
        runOnUiThread(() -> {
            Held held = typing.held;
            if (held == null || held.turn != turn || held.told != told) {
                return;
            }
            boolean isOther = held.from != -1 || !held.known.equals(text);
            BaseInputConnection.removeComposingSpans(held.text);
            if (!held.known.equals(text)) {
                held.text.replace(0, held.text.length(), text);
            }
            Selection.setSelection(held.text, start, end);
            held.know();
            InputMethodManager keyboard = getSystemService(InputMethodManager.class);
            if (isOther) {
                keyboard.restartInput(typing);
            } else {
                keyboard.updateSelection(typing, start, end, -1, -1);
            }
        });
    }

    private ActionMode menu;

    /** Android's own menu for a text, beside a part of the window. */
    void showMenu(int left, int top, int right, int bottom, boolean copies, boolean writes) {
        runOnUiThread(() -> {
            finishMenu();
            boolean pastes = writes && getSystemService(ClipboardManager.class).hasPrimaryClip();
            menu = getWindow().getDecorView().startActionMode(new ActionMode.Callback2() {
                private void add(Menu menu, int item, int name, boolean isThere) {
                    if (isThere) {
                        menu.add(Menu.NONE, item, item, name).setShowAsAction(MenuItem.SHOW_AS_ACTION_ALWAYS);
                    }
                }

                @Override
                public boolean onCreateActionMode(ActionMode mode, Menu menu) {
                    add(menu, 0, android.R.string.cut, copies && writes);
                    add(menu, 1, android.R.string.copy, copies);
                    add(menu, 2, android.R.string.paste, pastes);
                    add(menu, 3, android.R.string.selectAll, true);
                    return true;
                }

                @Override
                public boolean onPrepareActionMode(ActionMode mode, Menu menu) {
                    return false;
                }

                @Override
                public boolean onActionItemClicked(ActionMode mode, MenuItem item) {
                    menu(item.getItemId());
                    mode.finish();
                    return true;
                }

                @Override
                public void onDestroyActionMode(ActionMode mode) {
                    if (menu == mode) {
                        menu = null;
                    }
                }

                @Override
                public void onGetContentRect(ActionMode mode, View view, Rect area) {
                    area.set(left, top, right, bottom);
                }
            }, ActionMode.TYPE_FLOATING);
        });
    }

    void hideMenu() {
        runOnUiThread(this::finishMenu);
    }

    private void finishMenu() {
        if (menu != null) {
            menu.finish();
            menu = null;
        }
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

    /**
     * What the keyboard writes to. It shows nothing: the field on the page does. It takes the focus only while something
     * is written: Android gives that to any view that would, as when an app starts, and shows the keyboard for this one.
     */
    private final class Typing extends View {
        int turn;
        /** Of an input on the page. What is none only hears of what is written. */
        Held held;
        int inputType;
        int action;

        Typing() {
            super(EarkeepActivity.this);
            setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        }

        @Override
        public boolean onCheckIsTextEditor() {
            return true;
        }

        @Override
        public InputConnection onCreateInputConnection(EditorInfo info) {
            info.inputType = inputType;
            info.imeOptions = EditorInfo.IME_FLAG_NO_FULLSCREEN | EditorInfo.IME_FLAG_NO_EXTRACT_UI | action;
            if (held == null) {
                return new Connection(this, turn);
            }
            Field field = new Field(this, held);
            info.initialSelStart = held.start;
            info.initialSelEnd = held.end;
            info.initialCapsMode = field.getCursorCapsMode(inputType);
            info.setInitialSurroundingText(held.text);
            return field;
        }
    }

    /** The text of the input with the focus, as the keyboard knows it. The page has the last word. */
    private static final class Held {
        final int turn;
        final Editable text;
        /** Counts what was told. An answer of the page to something older comes too late. */
        int told;
        /** What the page knows. */
        String known;
        int start;
        int end;
        int from = -1;
        int to = -1;

        Held(int turn, String text, int start, int end) {
            this.turn = turn;
            this.text = new SpannableStringBuilder(text);
            Selection.setSelection(this.text, start, end);
            know();
        }

        /** Returns whether there is anything new in it. */
        boolean know() {
            int[] was = {start, end, from, to};
            String before = known;
            start = Math.min(Selection.getSelectionStart(text), Selection.getSelectionEnd(text));
            end = Math.max(Selection.getSelectionStart(text), Selection.getSelectionEnd(text));
            from = BaseInputConnection.getComposingSpanStart(text);
            to = BaseInputConnection.getComposingSpanEnd(text);
            known = text.toString();
            return !known.equals(before) || !Arrays.equals(was, new int[] {start, end, from, to});
        }
    }

    /** Has the text of an input, so that the keyboard can correct words in it and knows where a sentence starts. */
    private final class Field extends BaseInputConnection {
        private final Held held;
        private int batches;

        Field(View view, Held held) {
            super(view, true);
            this.held = held;
        }

        @Override
        public Editable getEditable() {
            // The class above asks before this one has it.
            return held == null ? null : held.text;
        }

        private void tell() {
            if (batches > 0 || !held.know()) {
                return;
            }
            held.told++;
            typed(held.turn, held.told, held.known, held.start, held.end, held.from, held.to);
            if (typing.held == held) {
                InputMethodManager keyboard = getSystemService(InputMethodManager.class);
                keyboard.updateSelection(typing, held.start, held.end, held.from, held.to);
            }
        }

        private boolean told(boolean isDone) {
            tell();
            return isDone;
        }

        @Override
        public boolean beginBatchEdit() {
            batches++;
            return true;
        }

        @Override
        public boolean endBatchEdit() {
            batches = Math.max(batches - 1, 0);
            tell();
            return batches > 0;
        }

        @Override
        public boolean commitText(CharSequence text, int caret) {
            // A line break is the key, which also sends a form.
            return text.toString().equals("\n") ? enter() : told(super.commitText(text, caret));
        }

        @Override
        public boolean setComposingText(CharSequence text, int caret) {
            return told(super.setComposingText(text, caret));
        }

        @Override
        public boolean setComposingRegion(int start, int end) {
            return told(super.setComposingRegion(start, end));
        }

        @Override
        public boolean finishComposingText() {
            boolean isDone = super.finishComposingText();
            return held == null ? isDone : told(isDone);
        }

        @Override
        public boolean setSelection(int start, int end) {
            return told(super.setSelection(start, end));
        }

        @Override
        public boolean deleteSurroundingText(int before, int after) {
            return told(super.deleteSurroundingText(before, after));
        }

        @Override
        public boolean deleteSurroundingTextInCodePoints(int before, int after) {
            return told(super.deleteSurroundingTextInCodePoints(before, after));
        }

        @Override
        public ExtractedText getExtractedText(ExtractedTextRequest request, int flags) {
            ExtractedText all = new ExtractedText();
            all.text = held.text.toString();
            all.selectionStart = Selection.getSelectionStart(held.text);
            all.selectionEnd = Selection.getSelectionEnd(held.text);
            return all;
        }

        @Override
        public boolean performEditorAction(int action) {
            return enter();
        }

        /** Some keyboards send keys for digits and to delete. They stay in order with the rest here. */
        @Override
        public boolean sendKeyEvent(KeyEvent event) {
            int code = event.getKeyCode();
            int letter = event.isCtrlPressed() || event.isAltPressed() ? 0 : event.getUnicodeChar();
            boolean isDown = event.getAction() == KeyEvent.ACTION_DOWN;
            if (code == KeyEvent.KEYCODE_ENTER) {
                return !isDown || enter();
            }
            if (code == KeyEvent.KEYCODE_DEL) {
                return !isDown || erase(event);
            }
            if (letter > 0 && !Character.isISOControl(letter)) {
                return !isDown || commitText(new String(Character.toChars(letter)), 1);
            }
            return super.sendKeyEvent(event);
        }

        /** What one press takes is for Android to say: all of an emoji, but only the accent of a letter. */
        private boolean erase(KeyEvent event) {
            beginBatchEdit();
            super.finishComposingText();
            ERASER.onKeyDown(EarkeepActivity.this.typing, held.text, KeyEvent.KEYCODE_DEL, event);
            endBatchEdit();
            return true;
        }

        private boolean enter() {
            finishComposingText();
            key(held.turn, "Enter");
            return true;
        }
    }

    /** For what is no input: it hears of what is written, and what it makes of that is not known here. */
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
            erase(turn, before, after, true);
            return true;
        }

        @Override
        public boolean deleteSurroundingTextInCodePoints(int before, int after) {
            erase(turn, before, after, false);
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
