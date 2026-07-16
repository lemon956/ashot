pub mod config;
pub mod document;
pub mod export;
pub mod filename;
pub mod history;
pub mod ocr;
pub mod workflow;

pub use config::{AppConfig, AppearanceMode, ConfigError};
pub use document::{
    Annotation, AnnotationData, AnnotationId, Color, DefaultTool, Document, MARKER_HIGHLIGHT_ALPHA,
    MARKER_STROKE_MULTIPLIER, Point, Rect, ResizeHandle, TextStyle, TextWeight,
    counter_radius_for_size, marker_highlight_color, marker_visual_stroke_width,
};
pub use export::{
    ExportFormat, default_export_format, default_jpeg_quality, draw_counter_cairo, draw_text_cairo,
    encode_image_bytes, render_document, save_document_png, transcode_png_bytes,
};
pub use filename::{deduplicated_path, render_filename};
pub use history::EditorHistory;
pub use ocr::{
    LinuxDistroFamily, OcrBackend, OcrLanguage, OcrLanguagePackages, default_ocr_filter_symbols,
    default_ocr_languages, default_ocr_space_engine, detect_linux_distro_family,
    language_install_command, language_package_for_distro, linux_distro_family_from_os_release,
    ocr_language_by_tesseract_code, search_ocr_languages,
};
pub use workflow::{SaveWorkflowError, finalize_capture_with_config, save_with_config};
