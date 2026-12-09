package io.github.danimagan.pdfepub;

import android.content.ContentProvider;
import android.content.ContentValues;
import android.content.Context;
import android.database.Cursor;
import android.database.MatrixCursor;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;
import java.io.File;
import java.io.FileNotFoundException;

/**
 * Da a otra app (el lector de libros) un EPUB convertido, con una dirección content:// que solo vale para esa app
 * y solo para leer (Android no deja pasar rutas file:// a otras apps). Hace lo mismo que FileProvider de AndroidX,
 * sin añadir esa biblioteca.
 *
 * El proveedor no se exporta: solo se puede abrir una dirección que la propia app haya dado con permiso de lectura,
 * y solo si es un .epub que existe.
 */
public class ProveedorArchivos extends ContentProvider {
    static Uri uri(Context c, File archivo) {
        return new Uri.Builder()
                .scheme("content")
                .authority(c.getPackageName() + ".archivos")
                .appendPath("epub")
                .appendPath(archivo.getAbsolutePath())
                .build();
    }

    private static File archivo(Uri uri) throws FileNotFoundException {
        if (uri.getPathSegments().size() != 2 || !"epub".equals(uri.getPathSegments().get(0))) {
            throw new FileNotFoundException(uri.toString());
        }
        File f = new File(uri.getPathSegments().get(1));
        if (!f.isAbsolute() || !f.getName().toLowerCase().endsWith(".epub") || !f.isFile()) {
            throw new FileNotFoundException(uri.toString());
        }
        return f;
    }

    @Override
    public boolean onCreate() {
        return true;
    }

    @Override
    public ParcelFileDescriptor openFile(Uri uri, String modo) throws FileNotFoundException {
        if (!"r".equals(modo)) throw new FileNotFoundException("solo lectura");
        return ParcelFileDescriptor.open(archivo(uri), ParcelFileDescriptor.MODE_READ_ONLY);
    }

    @Override
    public String getType(Uri uri) {
        return "application/epub+zip";
    }

    @Override
    public Cursor query(Uri uri, String[] columnas, String seleccion, String[] args, String orden) {
        File f;
        try {
            f = archivo(uri);
        } catch (FileNotFoundException e) {
            return null;
        }
        if (columnas == null) columnas = new String[] {OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE};
        MatrixCursor c = new MatrixCursor(columnas, 1);
        Object[] fila = new Object[columnas.length];
        for (int i = 0; i < columnas.length; i++) {
            if (OpenableColumns.DISPLAY_NAME.equals(columnas[i])) fila[i] = f.getName();
            else if (OpenableColumns.SIZE.equals(columnas[i])) fila[i] = f.length();
        }
        c.addRow(fila);
        return c;
    }

    @Override
    public Uri insert(Uri uri, ContentValues valores) {
        throw new UnsupportedOperationException();
    }

    @Override
    public int delete(Uri uri, String seleccion, String[] args) {
        throw new UnsupportedOperationException();
    }

    @Override
    public int update(Uri uri, ContentValues valores, String seleccion, String[] args) {
        throw new UnsupportedOperationException();
    }
}
