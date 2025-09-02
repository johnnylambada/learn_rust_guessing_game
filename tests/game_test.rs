use gussing_game::game::{Game, GameState};

#[test]
fn test_game_correct_guess_first_try() {
    let mut game = Game::new_with_secret(50);
    let result = game.guess(50);
    assert_eq!(result, GameState::Correct);
    assert_eq!(game.guesses(), 1);
}

#[test]
fn test_game_binary_search_to_3() {
    let mut game = Game::new_with_secret(3);
    let guesses = vec![50, 25, 12, 6, 3];
    let expected = vec![
        GameState::TooBig,
        GameState::TooBig,
        GameState::TooBig,
        GameState::TooBig,
        GameState::Correct,
    ];
    let results: Vec<_> = guesses.into_iter().map(|g| game.guess(g)).collect();
    assert_eq!(results, expected);
    assert_eq!(game.guesses(), 5);
}
