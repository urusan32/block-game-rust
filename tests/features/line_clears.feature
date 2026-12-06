Feature: Line clears, scoring and levels
  Full rows are cleared and the rows above move down. Clearing 1/2/3/4 lines
  scores 100/300/500/800 times (level + 1), using the level before the
  clear. The level goes up every 10 lines.

  Scenario: Clearing one line
    Given the pieces come in the order "O"
    And a new game
    And the board:
      """
      #.........
      ####..####
      """
    When I press Space
    Then the bottom rows are:
      """
      ..........
      #...##....
      """
    And the score is 136
    And the line count is 1
    And the "clear" sound was played

  Scenario: Clearing two lines
    Given the pieces come in the order "O"
    And a new game
    And the board:
      """
      ####..####
      ####..####
      """
    When I press Space
    Then the bottom rows are:
      """
      ..........
      ..........
      """
    And the score is 336
    And the line count is 2

  Scenario: Clearing three lines
    Given the pieces come in the order "I"
    And a new game
    And the board:
      """
      #####.####
      #####.####
      #####.####
      """
    When 800 ms pass
    And I press Up
    And I press Space
    Then the bottom rows are:
      """
      ..........
      .....#....
      """
    And the score is 532
    And the line count is 3

  Scenario: Clearing four lines has its own sound
    Given the pieces come in the order "I"
    And a new game
    And the board:
      """
      #####.####
      #####.####
      #####.####
      #####.####
      """
    When 800 ms pass
    And I press Up
    And I press Space
    Then the bottom rows are:
      """
      ..........
      """
    And the score is 832
    And the line count is 4
    And the "clear four" sound was played

  Scenario: Line scores are multiplied by level + 1
    Given the pieces come in the order "O"
    And a new game at level 5
    And the board:
      """
      ####..####
      """
    When I press Space
    Then the score is 636

  Scenario: The clear that reaches a new level scores at the old level
    Given the pieces come in the order "O"
    And a new game
    And 9 lines have been cleared
    And the board:
      """
      ####..####
      """
    When I press Space
    Then the score is 136
    And the line count is 10
    And the level is 1
    And the "level up" sound was played

  Scenario: The level counts from the starting level
    Given a new game at level 3
    And 25 lines have been cleared
    Then the level is 5
