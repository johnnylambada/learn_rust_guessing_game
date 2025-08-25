use gussing_game::ui::{Ui, UiError};
use gussing_game::game::Game;
use std::cell::RefCell;

struct MockUi {
    guesses: RefCell<Vec<u32>>,
    outputs: RefCell<Vec<(String, &'static str)>>,
}

impl MockUi {
    fn new(guesses: Vec<u32>) -> Self {
        MockUi {
            guesses: RefCell::new(guesses),
            outputs: RefCell::new(Vec::new()),
        }
    }
}

impl Ui for MockUi {
    fn info(&self, msg: &str) {
        self.outputs.borrow_mut().push((msg.to_string(), "info"));
    }
    fn error(&self, msg: &str) {
        self.outputs.borrow_mut().push((msg.to_string(), "error"));
    }
    fn success(&self, msg: &str) {
        self.outputs.borrow_mut().push((msg.to_string(), "success"));
    }
    fn get_guess(&self) -> Result<u32, UiError> {
        let mut guesses = self.guesses.borrow_mut();
        if guesses.is_empty() {
            Err(UiError::Quit)
        } else {
            Ok(guesses.remove(0))
        }
    }
}

#[test]
fn test_game_correct_guess_first_try() {
    let mock_ui = MockUi::new(vec![50]);
    let game = Game::new(50, &mock_ui);
    game.run();
    let expected = vec![
        ("Guess the number!".to_string(), "info"),
        ("Please input your guess.".to_string(), "info"),
        ("You got it!".to_string(), "success")
    ];
    assert_eq!(*mock_ui.outputs.borrow(), expected);
}

#[test]
fn test_game_binary_search_to_3() {
    let guesses = vec![50, 25, 12, 6, 3];
    let mock_ui = MockUi::new(guesses);
    let game = Game::new(3, &mock_ui);
    game.run();
    let expected = vec![
        ("Guess the number!".to_string(), "info"),
        ("Please input your guess.".to_string(), "info"),
        ("Too big!".to_string(), "error"),
        ("Please input your guess.".to_string(), "info"),
        ("Too big!".to_string(), "error"),
        ("Please input your guess.".to_string(), "info"),
        ("Too big!".to_string(), "error"),
        ("Please input your guess.".to_string(), "info"),
        ("Too big!".to_string(), "error"),
        ("Please input your guess.".to_string(), "info"),
        ("You got it!".to_string(), "success")
    ];
    assert_eq!(*mock_ui.outputs.borrow(), expected);
}
