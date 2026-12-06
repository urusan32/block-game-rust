Feature: Bag of 7 randomizer
  Each group of 7 consecutive pieces contains every shape exactly once,
  in shuffled order.

  Scenario Outline: Every group of 7 is a complete set
    When I draw 70 pieces from a bag with seed <seed>
    Then each group of 7 contains every shape exactly once

    Examples:
      | seed  |
      | 1     |
      | 42    |
      | 12345 |
