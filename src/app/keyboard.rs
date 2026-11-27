use super::{Command, ReadingApp};

impl ReadingApp {
    pub(super) fn keyboard(&mut self, context: &egui::Context) {
        if self.closing {
            return;
        }
        let mut commands = Vec::new();
        context.input_mut(|input| {
            if input.consume_key(egui::Modifiers::NONE, egui::Key::F11) {
                commands.push(Command::Fullscreen);
            }
            if input.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                commands.push(Command::Escape);
            }
        });
        if !context.text_edit_focused() && !self.failed {
            context.input_mut(|input| {
                for (key, command) in [
                    (egui::Key::Space, Command::TogglePlayback),
                    (egui::Key::ArrowUp, Command::AdjustSpeed(25)),
                    (egui::Key::ArrowDown, Command::AdjustSpeed(-25)),
                    (egui::Key::ArrowLeft, Command::Step(-1)),
                    (egui::Key::ArrowRight, Command::Step(1)),
                    (egui::Key::G, Command::JumpDialog),
                ] {
                    if input.consume_key(egui::Modifiers::NONE, key) {
                        commands.push(command);
                    }
                }
                if input.consume_key(egui::Modifiers::CTRL, egui::Key::S) {
                    commands.push(Command::Save);
                }
                if !self.busy && input.consume_key(egui::Modifiers::CTRL, egui::Key::O) {
                    commands.push(Command::Import);
                }
            });
        }
        for command in commands {
            self.command(command, context);
        }
        let dropped: Vec<_> = context.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|file| file.path().to_path_buf())
                .collect()
        });
        if !dropped.is_empty() && !self.busy && !self.failed {
            self.command(Command::ImportPaths(dropped), context);
        }
    }
}
