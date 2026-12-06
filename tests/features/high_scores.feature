Feature: High scores
  The top 10 scores are kept in scores.txt next to the game, one
  "INITIALS SCORE LEVEL" per line. A score that makes the top 10 asks for
  three initials and is then shown highlighted on the high score page.

  Scenario: No scores file means an empty list
    Given there is no scores file
    When the game starts up
    Then the high score list is empty

  Scenario: Loading skips bad lines, sorts, and keeps the top 10
    Given the scores file contains:
      """
      AAA 100 1
      BBB 900 3
      not a score line
      CCC 500 2
      DDD x 1
      abc 300 1
      EEE 700 2
      FFF 50 0
      GGG 600 2
      HHH 400 1
      III 800 3
      JJJ 200 1
      KKK 1000 4
      LLL 10 0
      """
    When the game starts up
    Then the high score list is:
      """
      KKK 1000 4
      BBB 900 3
      III 800 3
      EEE 700 2
      GGG 600 2
      CCC 500 2
      HHH 400 1
      JJJ 200 1
      AAA 100 1
      FFF 50 0
      """

  Scenario: Entering initials for a new high score
    Given there is no scores file
    And a new game
    And the player has 1200 points
    When the stack reaches the top
    Then the screen is "game over"
    And I am asked for my initials
    When I type "ab"
    Then the initials so far are "AB"
    When I press Backspace
    And I type "CDE"
    Then the initials so far are "ACD"
    When I press Enter
    Then the screen is "high scores"
    And the high score list is:
      """
      ACD 1200 0
      """
    And entry 1 is highlighted
    And the scores file contains:
      """
      ACD 1200 0
      """
    When I press Enter
    Then the screen is "main menu"

  Scenario: Three initials are needed
    Given a new game
    When the stack reaches the top
    And I type "AB"
    And I press Enter
    Then the screen is "game over"
    And the initials so far are "AB"

  Scenario: The level reached is recorded
    Given there is no scores file
    And a new game at level 3
    And the player has 2000 points
    When the stack reaches the top
    And I type "XYZ"
    And I press Enter
    Then the high score list is:
      """
      XYZ 2000 3
      """

  Scenario: A new score goes into its place and pushes out the 10th
    Given the scores file contains:
      """
      AAA 1000 5
      BBB 900 4
      CCC 800 4
      DDD 700 3
      EEE 600 3
      FFF 500 2
      GGG 400 2
      HHH 300 1
      III 200 1
      JJJ 100 0
      """
    And a new game
    And the player has 650 points
    When the stack reaches the top
    And I type "NEW"
    And I press Enter
    Then entry 5 is highlighted
    And the scores file contains:
      """
      AAA 1000 5
      BBB 900 4
      CCC 800 4
      DDD 700 3
      NEW 650 0
      EEE 600 3
      FFF 500 2
      GGG 400 2
      HHH 300 1
      III 200 1
      """

  Scenario: A tied score goes below the existing one
    Given the scores file contains:
      """
      AAA 1000 5
      BBB 600 3
      """
    And a new game
    And the player has 600 points
    When the stack reaches the top
    And I type "NEW"
    And I press Enter
    Then entry 3 is highlighted

  Scenario: A score that doesn't make the top 10
    Given the scores file contains:
      """
      AAA 1000 5
      BBB 900 4
      CCC 800 4
      DDD 700 3
      EEE 600 3
      FFF 500 2
      GGG 400 2
      HHH 300 1
      III 200 1
      JJJ 100 0
      """
    And a new game
    And the player has 100 points
    When the stack reaches the top
    Then the screen is "game over"
    And I am not asked for my initials
    When I press Esc
    Then the screen is "main menu"
    And the high score list is:
      """
      AAA 1000 5
      BBB 900 4
      CCC 800 4
      DDD 700 3
      EEE 600 3
      FFF 500 2
      GGG 400 2
      HHH 300 1
      III 200 1
      JJJ 100 0
      """

  Scenario: Enter also leaves the game over screen
    Given the scores file contains:
      """
      AAA 1000 5
      BBB 900 4
      CCC 800 4
      DDD 700 3
      EEE 600 3
      FFF 500 2
      GGG 400 2
      HHH 300 1
      III 200 1
      JJJ 100 0
      """
    And a new game
    When the stack reaches the top
    And I press Enter
    Then the screen is "main menu"

  Scenario: Leaving the high score page
    Given the game starts up
    And I select "High Scores"
    When I press Enter
    Then the screen is "main menu"
