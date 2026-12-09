package io.github.danimagan.pdfepub;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.os.Build;
import android.os.IBinder;
import java.io.File;

/**
 * Servicio en primer plano mientras se convierte: Android no para la app aunque se salga de ella, y la
 * notificación dice cómo va («Convirtiendo 2 de 5… · Mi libro.pdf») con un botón «Cancelar». La conversión la hace
 * Rust en su propio hilo; este servicio solo mantiene viva la app y la notificación.
 *
 * Al terminar, la notificación de progreso se quita y sale otra con el resumen; si se ha convertido un solo
 * libro, al tocarla se abre con el lector.
 */
public class ServicioConversion extends Service {
    private static final String CANAL_PROGRESO = "progreso";
    private static final String CANAL_FIN = "fin";
    private static final int ID_PROGRESO = 1;
    private static final int ID_FIN = 2;

    // Textos de la notificación de progreso (en el idioma de la app; los pone Rust)
    private static String cancelar = "Cancelar";
    private static String titulo = "pdf->epub";
    private static String texto = "";
    private static int milesimas = 0;

    static void empezar(Context c, String canal, String textoCancelar, String tituloInicial) {
        NotificationManager nm = c.getSystemService(NotificationManager.class);
        NotificationChannel ch = new NotificationChannel(CANAL_PROGRESO, canal, NotificationManager.IMPORTANCE_LOW);
        ch.setShowBadge(false);
        nm.createNotificationChannel(ch);
        cancelar = textoCancelar;
        titulo = tituloInicial;
        texto = "";
        milesimas = 0;
        try {
            c.startForegroundService(new Intent(c, ServicioConversion.class));
        } catch (Exception e) {
            // Android no deja empezar un servicio en primer plano desde el fondo: queda la notificación sola
            nm.notify(ID_PROGRESO, notificacionProgreso(c));
        }
    }

    static void progreso(Context c, String t, String x, int m) {
        titulo = t;
        texto = x;
        milesimas = m;
        c.getSystemService(NotificationManager.class).notify(ID_PROGRESO, notificacionProgreso(c));
    }

    static void terminar(Context c, String canal, String t, String x, String epub) {
        c.stopService(new Intent(c, ServicioConversion.class));
        NotificationManager nm = c.getSystemService(NotificationManager.class);
        nm.cancel(ID_PROGRESO);
        // Sin texto (se ha cancelado antes de convertir nada): no hay nada que contar
        if (x == null || x.isEmpty()) return;
        nm.createNotificationChannel(new NotificationChannel(CANAL_FIN, canal, NotificationManager.IMPORTANCE_DEFAULT));
        Intent abrir;
        if (epub != null && !epub.isEmpty() && new File(epub).isFile()) {
            abrir = new Intent(Intent.ACTION_VIEW);
            abrir.setDataAndType(ProveedorArchivos.uri(c, new File(epub)), "application/epub+zip");
            abrir.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_ACTIVITY_NEW_TASK);
        } else {
            abrir = new Intent(c, MainActivity.class);
            abrir.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        }
        PendingIntent pi = PendingIntent.getActivity(c, 2, abrir,
                PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
        Notification n = new Notification.Builder(c, CANAL_FIN)
                .setSmallIcon(R.drawable.ic_notificacion)
                .setContentTitle(t)
                .setContentText(x)
                .setStyle(new Notification.BigTextStyle().bigText(x))
                .setContentIntent(pi)
                .setAutoCancel(true)
                .build();
        nm.notify(ID_FIN, n);
    }

    private static Notification notificacionProgreso(Context c) {
        Intent volver = new Intent(c, MainActivity.class);
        PendingIntent abrirApp = PendingIntent.getActivity(c, 0, volver, PendingIntent.FLAG_IMMUTABLE);
        Intent parar = new Intent(c, MainActivity.class).setAction(MainActivity.ACCION_CANCELAR);
        PendingIntent cancelarPi = PendingIntent.getActivity(c, 1, parar, PendingIntent.FLAG_IMMUTABLE);
        Notification.Builder b = new Notification.Builder(c, CANAL_PROGRESO)
                .setSmallIcon(R.drawable.ic_notificacion)
                .setContentTitle(titulo)
                .setContentText(texto)
                .setProgress(1000, milesimas, milesimas == 0)
                .setOngoing(true)
                .setOnlyAlertOnce(true)
                .setCategory(Notification.CATEGORY_PROGRESS)
                .setContentIntent(abrirApp)
                .addAction(new Notification.Action.Builder(null, cancelar, cancelarPi).build());
        if (Build.VERSION.SDK_INT >= 31) b.setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE);
        return b.build();
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        Notification n = notificacionProgreso(this);
        if (Build.VERSION.SDK_INT >= 29) {
            startForeground(ID_PROGRESO, n, ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC);
        } else {
            startForeground(ID_PROGRESO, n);
        }
        return START_NOT_STICKY;
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
