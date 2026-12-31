    // (put into miniquad's MainActivity by packaging/build-android.sh)
    // The download page, when there is a newer version (called from src/platform.rs)
    public void openPage(String url) {
        try {
            startActivity(new android.content.Intent(android.content.Intent.ACTION_VIEW, android.net.Uri.parse(url)));
        } catch (android.content.ActivityNotFoundException e) {
            // no browser on this device: nothing to open it with
        }
    }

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
