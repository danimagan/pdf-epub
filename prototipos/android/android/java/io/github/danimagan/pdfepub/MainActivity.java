package io.github.danimagan.pdfepub;

import android.Manifest;
import android.app.NativeActivity;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.content.ContentResolver;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.provider.DocumentsContract;
import android.provider.OpenableColumns;
import android.provider.Settings;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.ArrayList;

/**
 * Prototipo de la fase 0: recibe PDF desde «Abrir con» y «Compartir», averigua su ruta real
 * y se los pasa a la parte en Rust (que llama a estos métodos por JNI).
 */
public class MainActivity extends NativeActivity {
    private final ArrayList<String> pendientes = new ArrayList<>();

    @Override
    protected void onCreate(Bundle estado) {
        System.loadLibrary("pdfium");
        super.onCreate(estado);
        if (Build.VERSION.SDK_INT >= 33) {
            requestPermissions(new String[] {Manifest.permission.POST_NOTIFICATIONS}, 1);
        }
        leerIntent(getIntent());
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        leerIntent(intent);
    }

    private void leerIntent(Intent intent) {
        if (intent == null || intent.getAction() == null) return;
        ArrayList<Uri> uris = new ArrayList<>();
        switch (intent.getAction()) {
            case Intent.ACTION_VIEW:
                if (intent.getData() != null) uris.add(intent.getData());
                break;
            case Intent.ACTION_SEND:
                Uri u = intent.getParcelableExtra(Intent.EXTRA_STREAM, Uri.class);
                if (u != null) uris.add(u);
                break;
            case Intent.ACTION_SEND_MULTIPLE:
                ArrayList<Uri> varias = intent.getParcelableArrayListExtra(Intent.EXTRA_STREAM, Uri.class);
                if (varias != null) uris.addAll(varias);
                break;
            default:
                return;
        }
        synchronized (pendientes) {
            for (Uri uri : uris) {
                String ruta = resolver(uri);
                if (ruta != null) pendientes.add(ruta);
            }
        }
    }

    /** Ruta real del archivo o, si no la tiene (adjuntos, nube), una copia en Descargas/pdf-epub. */
    private String resolver(Uri uri) {
        if ("file".equals(uri.getScheme())) return uri.getPath();
        String raiz = Environment.getExternalStorageDirectory().getPath();
        try {
            if (DocumentsContract.isDocumentUri(this, uri)) {
                String id = DocumentsContract.getDocumentId(uri);
                if ("com.android.externalstorage.documents".equals(uri.getAuthority())) {
                    String[] partes = id.split(":", 2);
                    if (partes.length == 2 && "primary".equalsIgnoreCase(partes[0])) {
                        return existe(raiz + "/" + partes[1]);
                    }
                }
                if (id.startsWith("raw:")) return existe(id.substring(4));
            }
        } catch (Exception ignorada) { }
        String datos = columna(uri, "_data");
        if (datos != null && existe(datos) != null) return datos;
        // Proveedores de gestores de archivos que llevan la ruta dentro de la URI.
        String camino = uri.getPath();
        if (camino != null) {
            int i = camino.indexOf("/storage/");
            if (i >= 0 && existe(camino.substring(i)) != null) return camino.substring(i);
            for (String prefijo : new String[] {"/external_files/", "/external/", "/root/"}) {
                int j = camino.indexOf(prefijo);
                if (j >= 0) {
                    String r = existe(raiz + "/" + camino.substring(j + prefijo.length()));
                    if (r != null) return r;
                }
            }
        }
        return copiarAReserva(uri);
    }

    private String existe(String ruta) {
        return ruta != null && new File(ruta).isFile() ? ruta : null;
    }

    private String columna(Uri uri, String nombre) {
        try (Cursor c = getContentResolver().query(uri, new String[] {nombre}, null, null, null)) {
            if (c != null && c.moveToFirst() && !c.isNull(0)) return c.getString(0);
        } catch (Exception ignorada) { }
        return null;
    }

    private String copiarAReserva(Uri uri) {
        String nombre = columna(uri, OpenableColumns.DISPLAY_NAME);
        if (nombre == null) nombre = "documento.pdf";
        File carpeta = new File(Environment.getExternalStoragePublicDirectory(
                Environment.DIRECTORY_DOWNLOADS), "pdf-epub");
        carpeta.mkdirs();
        File destino = new File(carpeta, nombre);
        ContentResolver cr = getContentResolver();
        try (InputStream in = cr.openInputStream(uri); OutputStream out = new FileOutputStream(destino)) {
            byte[] buf = new byte[1 << 16];
            int n;
            while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
            return destino.getPath();
        } catch (Exception e) {
            return null;
        }
    }

    // ---- Métodos que llama Rust por JNI ----

    public boolean hayPendientes() {
        synchronized (pendientes) { return !pendientes.isEmpty(); }
    }

    public String[] tomarPendientes() {
        synchronized (pendientes) {
            String[] r = pendientes.toArray(new String[0]);
            pendientes.clear();
            return r;
        }
    }

    public boolean tieneAccesoTotal() {
        return Environment.isExternalStorageManager();
    }

    public void pedirAccesoTotal() {
        Intent i = new Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION,
                Uri.parse("package:" + getPackageName()));
        i.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        startActivity(i);
    }

    public void notificar(String titulo, String texto) {
        NotificationManager nm = getSystemService(NotificationManager.class);
        nm.createNotificationChannel(new NotificationChannel(
                "conversion", "Conversión", NotificationManager.IMPORTANCE_DEFAULT));
        Notification n = new Notification.Builder(this, "conversion")
                .setSmallIcon(android.R.drawable.stat_sys_download_done)
                .setContentTitle(titulo)
                .setContentText(texto)
                .build();
        nm.notify(1, n);
    }
}
