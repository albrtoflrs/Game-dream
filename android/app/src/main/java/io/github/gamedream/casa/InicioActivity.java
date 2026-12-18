package io.github.gamedream.casa;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.NativeActivity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.os.Build;
import android.os.Bundle;
import android.widget.Toast;

import java.io.File;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;

/** Permite recuperar el juego aunque falle antes de crear la ventana de Bevy. */
public final class InicioActivity extends Activity {
    private String read(String name) {
        try {
            return new String(Files.readAllBytes(new File(getFilesDir(), name).toPath()),
                    StandardCharsets.UTF_8).trim();
        } catch (IOException ignored) {
            return "";
        }
    }

    private void write(String name, String value) {
        try {
            Files.write(new File(getFilesDir(), name).toPath(), value.getBytes(StandardCharsets.UTF_8));
        } catch (IOException error) {
            android.util.Log.w("GameDream", "No se pudo guardar " + name, error);
        }
    }

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        String version;
        try {
            version = getPackageManager().getPackageInfo(getPackageName(), 0).versionName;
        } catch (android.content.pm.PackageManager.NameNotFoundException impossible) {
            throw new IllegalStateException(impossible);
        }
        boolean same = version.equals(read("version-inicio"));
        boolean gl = same && "gl".equals(read("motor"));
        boolean safe = same && "1".equals(read("modo-seguro"));
        String detail = read("ultimo-cierre.txt");
        if (!same || (detail.isEmpty() && read("arrancando").isEmpty())) {
            launch(version, gl, safe);
            return;
        }
        String report = Build.MODEL + " · Android " + Build.VERSION.RELEASE + " · " + version
                + " · " + (gl ? "OpenGL ES" : "Vulkan") + (safe ? " · Modo seguro" : "")
                + "\n\n" + (detail.isEmpty() ? "El arranque se interrumpió antes de llegar al menú." : detail);
        AlertDialog dialog = new AlertDialog.Builder(this)
                .setTitle("La casa que respira · Recuperación")
                .setMessage(report + "\n\nElige cómo volver a entrar en modo seguro.")
                .setPositiveButton("Vulkan", (d, which) -> launch(version, false, true))
                .setNegativeButton("OpenGL ES", (d, which) -> launch(version, true, true))
                .setNeutralButton("Copiar informe", null)
                .setOnCancelListener(d -> finish())
                .show();
        dialog.getButton(AlertDialog.BUTTON_NEUTRAL).setOnClickListener(view -> {
            getSystemService(ClipboardManager.class).setPrimaryClip(ClipData.newPlainText("Game Dream", report));
            Toast.makeText(this, "Informe copiado", Toast.LENGTH_SHORT).show();
        });
    }

    private void launch(String version, boolean gl, boolean safe) {
        write("version-inicio", version);
        write("motor", gl ? "gl" : "vulkan");
        write("modo-seguro", safe ? "1" : "0");
        write("ultimo-cierre.txt", "");
        // También detecta fallos al cargar libcasa.so, antes de entrar en Rust.
        write("arrancando", version);
        startActivity(new Intent(this, NativeActivity.class));
        finish();
    }
}
