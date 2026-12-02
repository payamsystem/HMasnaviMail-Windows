#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

const APP_URL: &str = "https://mail.hmasnavi.ir/";

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let url = url::Url::parse(APP_URL)?;
            tauri::WebviewWindowBuilder::new(
                app,
                "main",
                tauri::WebviewUrl::External(url),
            )
            .title("HMasnavi Mail")
            .inner_size(1360.0, 900.0)
            .min_inner_size(980.0, 650.0)
            .center()
            .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("خطا در اجرای برنامه HMasnavi Mail");
}
