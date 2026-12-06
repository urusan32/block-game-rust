Feature: Spawning and game over
  Pieces spawn in their starting rotation in the top two rows, centred in
  columns 3-6. If that spot is blocked, other columns are tried in the order
  0, -1, +1, -2, +2, ... If nothing fits, the game ends.

  Scenario: A T piece spawns centred
    Given the pieces come in the order "T O"
    And a new game
    Then the falling piece is T
    And the next piece is O
    And the top rows are:
      """
      ....@.....
      ...@@@....
      ..........
      """

  Scenario: An I piece spawns flat in the top row
    Given the pieces come in the order "I"
    And a new game
    Then the top rows are:
      """
      ...@@@@...
      ..........
      """

  Scenario: An O piece spawns in the middle
    Given the pieces come in the order "O"
    And a new game
    Then the top rows are:
      """
      ....@@....
      ....@@....
      ..........
      """

  Scenario: The next piece is released when a piece locks
    Given the pieces come in the order "O T I"
    And a new game
    When I press Space
    Then the falling piece is T
    And the next piece is I
    And the piece's top row is 0

  Scenario: A blocked spawn shifts sideways to the first free spot
    Given the pieces come in the order "O T"
    And a new game
    And columns 4 to 5 are filled from row 2 down
    When I press Space
    Then the screen is "playing"
    And the falling piece is T
    And the top rows are:
      """
      ..@.##....
      .@@@##....
      """

  Scenario: The game ends when no spawn position fits
    Given a new game
    When the stack reaches the top
    Then the screen is "game over"
    And the "game over" sound was played
    And the menu music is playing
