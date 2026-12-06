Feature: Moving sideways
  Left and Right move the piece one column, unless a wall or the stack is
  in the way.

  Background:
    Given the pieces come in the order "T"
    And a new game

  Scenario: Moving left
    When I press Left
    Then the piece's left column is 2
    And the "move" sound was played

  Scenario: Moving right
    When I press Right
    Then the piece's left column is 4

  Scenario: The left wall stops the piece
    When I press Left 5 times
    Then the piece's left column is 0

  Scenario: The right wall stops the piece
    When I press Right 10 times
    Then the piece's left column is 7

  Scenario: The stack stops the piece
    Given columns 0 to 1 are filled from row 0 down
    When I press Left 3 times
    Then the piece's left column is 2
