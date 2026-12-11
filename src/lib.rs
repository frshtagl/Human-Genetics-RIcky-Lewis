pub mod book;
pub mod storage;

slint::include_modules!();

#[cfg(not(target_os = "android"))]
pub fn run_desktop() -> Result<(), Box<dyn std::error::Error>> {
    let app = AppWindow::new()?;
    app.run()?;
    Ok(())
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("Failed to initialize Slint Android backend");

    let app_window = AppWindow::new().expect("Failed to create application window");
    app_window.run().expect("Failed to run application");
}
