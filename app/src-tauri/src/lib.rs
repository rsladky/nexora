mod vision;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(vision::VisionController::default())
        .invoke_handler(tauri::generate_handler![
            vision::start_vision,
            vision::stop_vision,
            vision::vision_status,
            vision::acknowledge_frame,
        ])
        .build(tauri::generate_context!())
        .expect("initialisation Tauri")
        .run(|app, event| {
            if matches!(
                event,
                tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit
            ) {
                vision::stop_on_exit(app);
            }
        });
}
