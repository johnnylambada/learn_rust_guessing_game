use crate::ui::{Ui, UiError};
use crate::game::Game;

struct MockUi {
    guesses: Vec<u32>,
    outputs: Vec<String>,
}

impl MockUi {
    fn new(guesses: Vec<u32>) -> Self {
        MockUi { guesses, outputs: Vec::new() }
    }
}

impl Ui for MockUi {
    fn write_output(&self, msg: &str) {
        // We need to mutate outputs, so use interior mutability
        let outputs = unsafe { &mut *(self as *const _ as *mut MockUi) };
        outputs.outputs.push(msg.to_string());
    }
    fn get_guess(&self) -> Result<u32, UiError> {
        let guesses = unsafe { &mut *(self as *const _ as *mut MockUi) };
        if guesses.guesses.is_empty() {
            Err(UiError::Quit)
        } else {
            Ok(guesses.guesses.remove(0))
        }
    }
}

#[test]
fn test_game_correct_guess_first_try() {
    let mut mock_ui = MockUi::new(vec![50]);
    let game = Game::new(50, &mock_ui);
    game.run();
    let expected = vec![
        "Guess the number!",
        "Please input your guess.",
        "You got it!"
    ];
    assert_eq!(mock_ui.outputs, expected);
}
