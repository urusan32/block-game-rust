Feature: Holding Left or Right
  Holding a direction moves once at once, then repeats after 170 ms, then
  every 50 ms. If both are held, the one pressed last wins.

  Background:
    Given the pieces come in the order "T"
    And a new game

  Scenario: Holding Left repeats after the delay, then quickly
    When I hold Left
    Then the piece's left column is 2
    When 169 ms pass
    Then the piece's left column is 2
    When 1 ms passes
    Then the piece's left column is 1
    When 49 ms pass
    Then the piece's left column is 1
    When 1 ms passes
    Then the piece's left column is 0

  Scenario: Releasing before the delay moves only once
    When I hold Right
    And 100 ms pass
    And I release Right
    And 200 ms pass
    Then the piece's left column is 4

  Scenario: The most recently pressed direction wins
    When I hold Left
    And I hold Right
    Then the piece's left column is 3
    When 170 ms pass
    Then the piece's left column is 4

  Scenario: Releasing the newer direction hands back to the older one
    When I hold Left
    And I hold Right
    And I release Right
    And 169 ms pass
    Then the piece's left column is 3
    When 1 ms passes
    Then the piece's left column is 2
