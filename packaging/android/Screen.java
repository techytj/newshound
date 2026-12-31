package rust.newshound;

// Tells the game how dense the screen is, so type is the same size on every phone
// (src/platform.rs).
public class Screen {
    public native static void density(float d);
}
