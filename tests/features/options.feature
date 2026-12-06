Feature: Options
  Music on/off, music volume 0-10, sound effects on/off, starting level 0-9.
  Left / Right change the selected value; Enter toggles or steps it up,
  wrapping around. Options are not saved.

  Background:
    Given the game starts up
    And I select "Options"

  Scenario: Default options
    Then the menu shows "Music: On"
    And the menu shows "Music volume: 7"
    And the menu shows "Sound effects: On"
    And the menu shows "Starting level: 0"

  Scenario: Turning the music off
    When I select "Music"
    Then the menu shows "Music: Off"
    And no music is playing
    When I press Esc
    And I select "Start"
    Then no music is playing

  Scenario: Volume goes up to 10 and down to 0
    When I press Down
    And I press Right 5 times
    Then the menu shows "Music volume: 10"
    When I press Left 11 times
    Then the menu shows "Music volume: 0"

  Scenario: Enter steps the volume up and wraps around
    When I press Down
    And I press Enter 4 times
    Then the menu shows "Music volume: 0"

  Scenario: Starting level is limited to 0-9
    When I press Down 3 times
    And I press Right 12 times
    Then the menu shows "Starting level: 9"

  Scenario: The starting level applies to the next game
    When I select "Starting level"
    And I press Right 2 times
    And I press Esc
    And I select "Start"
    Then the level is 3
    When 549 ms pass
    Then the piece's top row is 0
    When 1 ms passes
    Then the piece's top row is 1

  Scenario: Turning sound effects off
    When I select "Sound effects"
    Then the menu shows "Sound effects: Off"
    When I select "Back"
    And I select "Start"
    And I press Left
    And I press Up
    Then the "move" sound was not played
    And the "rotate" sound was not played

  Scenario: Back returns to the main menu
    When I select "Back"
    Then the screen is "main menu"
