// Rename the selected project_type main file to main.rs
let project_type = variable::get("project_type");
let source = `src/main-${project_type}.rs`;

file::rename(source, "src/main.rs");

// Set up the views module for tui and gui variations
if project_type == "tui" {
    file::delete("src/views/counter_view_gui.rs");
    file::rename("src/views/counter_view.rs", "src/views/counter_view.rs");
    file::write("src/views/mod.rs", "pub mod counter_view;\n");
} else if project_type == "gui" {
    file::delete("src/views/counter_view.rs");
    file::rename("src/views/counter_view_gui.rs", "src/views/counter_view.rs");
    file::write("src/views/mod.rs", "pub mod counter_view;\n");
}
