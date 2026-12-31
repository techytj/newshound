    // (put into miniquad's MainActivity by packaging/build-android.sh)
    // Back leaves the game, the way every other app does
    @Override
    public boolean dispatchKeyEvent(KeyEvent e) {
        if (e.getKeyCode() == KeyEvent.KEYCODE_BACK) {
            if (e.getAction() == KeyEvent.ACTION_UP) {
                moveTaskToBack(true);
            }
            return true;
        }
        return super.dispatchKeyEvent(e);
    }
