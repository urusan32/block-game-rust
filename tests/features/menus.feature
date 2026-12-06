Feature: Menus
  Up / Down choose, Enter selects, Esc goes back.

  Scenario: The game starts on the main menu
    When the game starts up
    Then the screen is "main menu"
    And the selected item is "Start"
    And the menu shows "High Scores"
    And the menu shows "Options"
    And the menu shows "Exit"
    And the menu music is playing

  Scenario: Moving through the menu
    Given the game starts up
    When I press Down
    Then the selected item is "High Scores"
    And the "menu move" sound was played

  Scenario: The selection wraps around
    Given the game starts up
    When I press Up
    Then the selected item is "Exit"

  Scenario: Starting a game
    Given the game starts up
    When I select "Start"
    Then the screen is "playing"
    And the game music is playing
    And the score is 0
    And the level is 0
    And the line count is 0

  Scenario: Opening the high scores and going back
    Given the game starts up
    When I select "High Scores"
    Then the screen is "high scores"
    When I press Esc
    Then the screen is "main menu"

  Scenario: Opening the options and going back
    Given the game starts up
    When I select "Options"
    Then the screen is "options"
    When I press Esc
    Then the screen is "main menu"

  Scenario: Exiting
    Given the game starts up
    When I select "Exit"
    Then the game exits
