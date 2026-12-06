Feature: Pause
  Esc or P pauses and resumes. While paused the play area is hidden, nothing
  moves and Q quits to the main menu.

  Background:
    Given the pieces come in the order "T"
    And a new game

  Scenario: Pausing stops the game
    When I press Esc
    Then the screen is "paused"
    And the play area is hidden
    And the music is paused
    When 2000 ms pass
    And I press Left
    Then the piece's top row is 0
    And the piece's left column is 3

  Scenario: Resuming with P
    When I press P
    And I press P
    Then the screen is "playing"
    And the play area is visible
    And the game music is playing
    When 800 ms pass
    Then the piece's top row is 1

  Scenario: Quitting to the main menu
    When I press Esc
    And I press Q
    Then the screen is "main menu"
    And the menu music is playing

  Scenario: Q does nothing while playing
    When I press Q
    Then the screen is "playing"
