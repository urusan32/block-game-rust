Feature: Rotation
  Z rotates counter-clockwise, X or Up clockwise. If the rotated piece
  doesn't fit, it is shifted sideways by 0, -1, +1, -2, +2 columns; if none
  fit, nothing happens. The top of the board blocks like a wall.

  Scenario: Rotating clockwise with Up
    Given the pieces come in the order "T"
    And a new game
    When I press Up
    Then the top rows are:
      """
      ....@.....
      ....@@....
      ....@.....
      """
    And the "rotate" sound was played

  Scenario: Rotating clockwise with X
    Given the pieces come in the order "T"
    And a new game
    When I press X
    Then the top rows are:
      """
      ....@.....
      ....@@....
      ....@.....
      """

  Scenario: Rotating counter-clockwise with Z
    Given the pieces come in the order "T"
    And a new game
    When I press Z
    Then the top rows are:
      """
      ....@.....
      ...@@.....
      ....@.....
      """

  Scenario: Four rotations return to the start
    Given the pieces come in the order "L"
    And a new game
    When I press X 4 times
    Then the top rows are:
      """
      .....@....
      ...@@@....
      """

  Scenario: Rotating against the wall shifts the piece away from it
    Given the pieces come in the order "T"
    And a new game
    When I press Up
    And I press Left 4 times
    Then the top rows are:
      """
      @.........
      @@........
      @.........
      """
    When I press Z
    Then the top rows are:
      """
      .@........
      @@@.......
      ..........
      """

  Scenario: Rotating against the stack shifts the piece away from it
    Given the pieces come in the order "I"
    And a new game
    And 800 ms pass
    And I press Up
    And columns 6 to 9 are filled from row 0 down
    When I press Up
    Then the top rows are:
      """
      ......####
      ......####
      ..@@@@####
      """

  Scenario: The I piece can't stand up until it has fallen one row
    Given the pieces come in the order "I"
    And a new game
    When I press Up
    Then the top rows are:
      """
      ...@@@@...
      ..........
      """
    And the "rotate" sound was not played
    When 800 ms pass
    And I press Up
    Then the top rows are:
      """
      .....@....
      .....@....
      .....@....
      .....@....
      """
