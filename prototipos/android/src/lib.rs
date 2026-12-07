//! Prototipo de la fase 0 en Android.
//!
//! Comprueba lo más arriesgado del proyecto:
//! 1. Que *pdf->epub* aparece en «Abrir con» de un PDF y recibe el archivo (parte en Java).
//! 2. Que, con «Acceso a todos los archivos», se puede escribir junto al PDF.
//! 3. Que PDFium funciona en Android y que la interfaz de Slint se ve.
//! 4. Que se puede mostrar una notificación al terminar.

use jni::objects::{JObject, JObjectArray, JString, JValue};
use jni::JavaVM;
use pdfium_render::prelude::*;
use slint::android::AndroidApp;

slint::slint! {
    #[edition = "1.19"]
    import { Button, VerticalBox, ScrollView } from "std-widgets.slint";
    export component Principal inherits Window {
        in property <string> informe;
        in property <bool> falta-permiso;
        callback pedir-permiso();
        callback revisar();
        VerticalBox {
            Text { text: "Conversor PDF a EPUB"; font-size: 24px; font-weight: 700; }
            Text { text: "Prototipo de la fase 0"; color: #666; }
            if falta-permiso: Button {
                text: "Conceder «Acceso a todos los archivos»";
                clicked => { root.pedir-permiso(); }
            }
            Button { text: "Volver a revisar"; clicked => { root.revisar(); } }
            ScrollView {
                Text { text: informe; wrap: word-wrap; }
            }
        }
    }
}

/// Llama a un método de la actividad (MainActivity.java) que devuelve un `String[]`.
fn pendientes(vm: &JavaVM, actividad: &JObject) -> Vec<String> {
    let mut env = vm.attach_current_thread().expect("JNI");
    let arr = env
        .call_method(actividad, "tomarPendientes", "()[Ljava/lang/String;", &[])
        .and_then(|v| v.l())
        .expect("tomarPendientes");
    let arr = JObjectArray::from(arr);
    let n = env.get_array_length(&arr).unwrap_or(0);
    (0..n)
        .filter_map(|i| {
            let o = env.get_object_array_element(&arr, i).ok()?;
            env.get_string(&JString::from(o)).ok().map(|s| s.into())
        })
        .collect()
}

fn llamar_bool(vm: &JavaVM, actividad: &JObject, metodo: &str) -> bool {
    let mut env = vm.attach_current_thread().expect("JNI");
    env.call_method(actividad, metodo, "()Z", &[]).and_then(|v| v.z()).unwrap_or(false)
}

fn llamar_void(vm: &JavaVM, actividad: &JObject, metodo: &str, args: &[&str]) {
    let mut env = vm.attach_current_thread().expect("JNI");
    let cadenas: Vec<JObject> = args.iter().map(|a| env.new_string(a).unwrap().into()).collect();
    let valores: Vec<JValue> = cadenas.iter().map(JValue::Object).collect();
    let firma = format!("({})V", "Ljava/lang/String;".repeat(args.len()));
    let _ = env.call_method(actividad, metodo, &firma, &valores);
}

/// Lee el PDF con PDFium y escribe `<nombre>.txt` a su lado.
fn procesar(pdfium: &Pdfium, ruta: &str) -> String {
    let inicio = std::time::Instant::now();
    let doc = match pdfium.load_pdf_from_file(ruta, None) {
        Ok(d) => d,
        Err(e) => return format!("❌ {ruta}\n   no se puede abrir: {e:?}"),
    };
    let paginas = doc.pages().len();
    let marcadores = doc.bookmarks().iter().count();
    let salida = std::path::Path::new(ruta).with_extension("txt");
    let texto = format!("{paginas} páginas, {marcadores} marcadores, leído en {:?}\n", inicio.elapsed());
    match std::fs::write(&salida, &texto) {
        Ok(()) => format!("✅ {ruta}\n   {texto}   escrito: {}", salida.display()),
        Err(e) => format!("⚠️ {ruta}\n   {texto}   NO se pudo escribir {}: {e}", salida.display()),
    }
}

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    // SAFETY: punteros válidos que da android-activity durante toda la vida de la app.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut _) }.expect("JavaVM");
    let actividad = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
    let vm = std::rc::Rc::new(vm);
    // `JObject` de la actividad: global para usarlo desde los callbacks.
    let actividad = {
        let env = vm.attach_current_thread().expect("JNI");
        std::rc::Rc::new(env.new_global_ref(actividad).expect("global ref"))
    };

    slint::android::init(app).unwrap();
    let pdfium = std::rc::Rc::new(Pdfium::new(
        Pdfium::bind_to_library("libpdfium.so").expect("libpdfium.so"),
    ));
    let ventana = Principal::new().unwrap();

    let revisar = {
        let (vm, actividad, pdfium) = (vm.clone(), actividad.clone(), pdfium.clone());
        let debil = ventana.as_weak();
        move || {
            let v = debil.unwrap();
            let permiso = llamar_bool(&vm, actividad.as_obj(), "tieneAccesoTotal");
            v.set_falta_permiso(!permiso);
            let rutas = pendientes(&vm, actividad.as_obj());
            if rutas.is_empty() {
                v.set_informe("Sin archivos pendientes. Abre un PDF con «pdf->epub» desde el gestor de archivos.".into());
                return;
            }
            let lineas: Vec<String> = rutas.iter().map(|r| procesar(&pdfium, r)).collect();
            let resumen = format!("{} archivo(s) procesado(s)", rutas.len());
            llamar_void(&vm, actividad.as_obj(), "notificar", &["pdf->epub", &resumen]);
            v.set_informe(format!("Acceso a todos los archivos: {}\n\n{}", if permiso { "sí" } else { "NO" }, lineas.join("\n\n")).into());
        }
    };
    {
        let (vm, actividad) = (vm.clone(), actividad.clone());
        ventana.on_pedir_permiso(move || llamar_void(&vm, actividad.as_obj(), "pedirAccesoTotal", &[]));
    }
    ventana.on_revisar(revisar.clone());
    // Revisa al arrancar y cada segundo (por si llega otro PDF con la app abierta).
    revisar();
    let temporizador = slint::Timer::default();
    temporizador.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(1), {
        let (vm, actividad) = (vm.clone(), actividad.clone());
        let revisar = revisar.clone();
        move || {
            if llamar_bool(&vm, actividad.as_obj(), "hayPendientes") {
                revisar();
            }
        }
    });
    ventana.run().unwrap();
}
