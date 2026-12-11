Feature: Soft drop and hard drop
  Holding Down shortens the tick interval to 50 ms (or the normal interval,
  if shorter) and scores 1 point per row. Soft drop ends when the piece
  locks; Down must be released and pressed again for the next piece. Space drops the piece as far as it
  goes, scores 2 points per row and locks it immediately.

  Scenario: Soft drop falls a row every 50 ms
    Given the pieces come in the order "T"
    And a new game
    When I hold Down
    And 49 ms pass
    Then the piece's top row is 0
    When 1 ms passes
    Then the piece's top row is 1
    And the score is 1

  Scenario: Soft drop scores a point per row
    Given the pieces come in the order "T"
    And a new game
    When I hold Down
    And 500 ms pass
    Then the piece's top row is 10
    And the score is 10

  Scenario: Releasing Down returns to normal speed
    Given the pieces come in the order "T"
    And a new game
    When I hold Down
    And 100 ms pass
    And I release Down
    And 799 ms pass
    Then the piece's top row is 2
    When 1 ms passes
    Then the piece's top row is 3
    And the score is 2

  Scenario: Soft drop still locks on a failed tick
    Given the pieces come in the order "O T"
    And a new game
    When I hold Down
    And 950 ms pass
    Then the bottom rows are:
      """
      ....##....
      ....##....
      """
    And the score is 18
    And the falling piece is T
    And the piece's top row is 0

  Scenario: Soft drop does not carry over to the next piece
    Given the pieces come in the order "O T"
    And a new game
    When I hold Down
    And 950 ms pass
    Then the falling piece is T
    And the piece's top row is 0
    When 799 ms pass
    Then the piece's top row is 0
    When 1 ms passes
    Then the piece's top row is 1
    And the score is 18

  Scenario: Pressing Down again soft drops the next piece
    Given the pieces come in the order "O T"
    And a new game
    When I hold Down
    And 950 ms pass
    And I release Down
    And I hold Down
    And 49 ms pass
    Then the piece's top row is 0
    When 1 ms passes
    Then the piece's top row is 1
    And the score is 19

  Scenario: Soft drop does not carry over after a hard drop
    Given the pieces come in the order "O T"
    And a new game
    When I hold Down
    And I press Space
    Then the falling piece is T
    When 799 ms pass
    Then the piece's top row is 0
    When 1 ms passes
    Then the piece's top row is 1
    And the score is 36

  Scenario: Pressing Down late in a tick drops only one row at once
    Given the pieces come in the order "T"
    And a new game
    When 700 ms pass
    And I hold Down
    And 1 ms passes
    Then the piece's top row is 1
    And the score is 1
    When 49 ms pass
    Then the piece's top row is 1
    When 1 ms passes
    Then the piece's top row is 2
    And the score is 2

  Scenario: Time already waited counts toward the first soft drop tick
    Given the pieces come in the order "T"
    And a new game
    When 30 ms pass
    And I hold Down
    And 19 ms pass
    Then the piece's top row is 0
    When 1 ms passes
    Then the piece's top row is 1

  Scenario: Soft drop never slows down a fast level
    Given the pieces come in the order "T"
    And a new game at level 9
    And 70 lines have been cleared
    When I hold Down
    And 49 ms pass
    Then the piece's top row is 0
    When 1 ms passes
    Then the piece's top row is 1

  Scenario: Hard drop to the floor
    Given the pieces come in the order "O T"
    And a new game
    When I press Space
    Then the bottom rows are:
      """
      ....##....
      ....##....
      """
    And the score is 36
    And the "lock" sound was played
    And the falling piece is T

  Scenario: Hard drop onto the stack
    Given the pieces come in the order "O"
    And a new game
    And the board:
      """
      #.#.#.#.#.
      """
    When I press Space
    Then the bottom rows are:
      """
      ....##....
      ....##....
      #.#.#.#.#.
      """
    And the score is 34
