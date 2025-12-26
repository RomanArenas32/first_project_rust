use eframe::egui;
use rand::Rng;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 500.0])
            .with_resizable(true),
        ..Default::default()
    };
    
    eframe::run_native(
        "Guessing Game",
        options,
        Box::new(|_cc| Ok(Box::new(GuessingGame::default()))),
    )
}

struct GuessingGame {
    secret_number: u32,
    guess_input: String,
    message: String,
    message_color: egui::Color32,
    game_over: bool,
}

impl Default for GuessingGame {
    fn default() -> Self {
        Self {
            secret_number: rand::rng().random_range(1..=100),
            guess_input: String::new(),
            message: String::from("Guess a number between 1 and 100"),
            message_color: egui::Color32::GRAY,
            game_over: false,
        }
    }
}

impl eframe::App for GuessingGame {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                
                ui.heading("🎮 Guessing Game");
                ui.add_space(30.0);
                
                ui.label("Enter your number:");
                ui.add_space(10.0);
                
                ui.add_enabled_ui(!self.game_over, |ui| {
                    ui.add_sized(
                        [200.0, 30.0],
                        egui::TextEdit::singleline(&mut self.guess_input)
                            .hint_text("1-100")
                    )
                });
                
                ui.add_space(20.0);
                
                if ui.add_enabled_ui(!self.game_over, |ui| {
                    ui.add_sized([200.0, 40.0], egui::Button::new("Check"))
                }).inner.clicked() || (ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.game_over) {
                    self.check_guess();
                }
                
                ui.add_space(20.0);
                
                ui.label(
                    egui::RichText::new(&self.message)
                        .size(16.0)
                        .color(self.message_color)
                );
                
                if self.game_over {
                    ui.add_space(20.0);
                    if ui.add_sized([200.0, 40.0], egui::Button::new("Play again")).clicked() {
                        self.reset_game();
                    }
                }
                
                ui.add_space(10.0);
                
                if ui.add_sized([200.0, 35.0], egui::Button::new("🔄 Regenerate Number")).clicked() {
                    self.reset_game();
                }
            });
        });
    }
}

impl GuessingGame {
    fn check_guess(&mut self) {
        match self.guess_input.trim().parse::<u32>() {
            Ok(guess) => {
                if guess == self.secret_number {
                    self.message = format!("🎉 Success! The number was {}", self.secret_number);
                    self.message_color = egui::Color32::GREEN;
                    self.game_over = true;
                } else {
                    self.message = format!("❌ Error: Wrong! The number was {}", self.secret_number);
                    self.message_color = egui::Color32::RED;
                    self.game_over = true;
                }
            }
            Err(_) => {
                self.message = String::from("⚠️ Please enter a valid number");
                self.message_color = egui::Color32::YELLOW;
            }
        }
    }
    
    fn reset_game(&mut self) {
        self.secret_number = rand::rng().random_range(1..=100);
        self.guess_input.clear();
        self.message = String::from("Guess a number between 1 and 100");
        self.message_color = egui::Color32::GRAY;
        self.game_over = false;
    }
}
