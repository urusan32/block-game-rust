Feature: Gravity and locking
  The piece falls one row per gravity tick. On a tick where it can't fall,
  it locks. Between ticks it can still slide and rotate, even when resting.

  Scenario: The piece falls one row per tick at level 0
    Given the pieces come in the order "T"
    And a new game
    When 799 ms pass
    Then the piece's top row is 0
    When 1 ms passes
    Then the piece's top row is 1

  Scenario Outline: The tick interval depends on the level
    Given the pieces come in the order "T"
    And a new game at level <level>
    When <before> ms pass
    Then the piece's top row is 0
    When 1 ms passes
    Then the piece's top row is 1

    Examples:
      | level | before |
      | 1     | 719    |
      | 5     | 379    |
      | 8     | 129    |
      | 9     | 99     |

  Scenario Outline: Fast levels beyond the starting levels
    Given the pieces come in the order "T"
    And a new game at level 9
    And <lines> lines have been cleared
    When <before> ms pass
    Then the piece's top row is 0
    When 1 ms passes
    Then the piece's top row is 1

    Examples:
      | lines | before |
      | 10    | 79     |
      | 40    | 69     |
      | 70    | 49     |
      | 200   | 49     |

  Scenario: Moving does not reset the gravity clock
    Given the pieces come in the order "T"
    And a new game
    When 400 ms pass
    And I press Left
    And 400 ms pass
    Then the piece's top row is 1

  Scenario: A resting piece can slide just before it locks
    Given the pieces come in the order "O T"
    And a new game
    When 14400 ms pass
    Then the piece's top row is 18
    When 799 ms pass
    And I press Left
    Then the bottom rows are:
      """
      ...@@.....
      ...@@.....
      """
    When 1 ms passes
    Then the bottom rows are:
      """
      ...##.....
      ...##.....
      """
    And the "lock" sound was played
    And the falling piece is T
    And the piece's top row is 0

  Scenario: Rotating a resting piece is allowed
    Given the pieces come in the order "I"
    And a new game
    When 800 ms pass
    And I press Up
    And 12800 ms pass
    Then the bottom rows are:
      """
      .....@....
      .....@....
      .....@....
      .....@....
      """
    When I press Up
    Then the bottom rows are:
      """
      ...@@@@...
      ..........
      """
