# How to play

Walk to the right, jump on enemies, do not fall down,
and reach the white finish blocks at the end of the level.
Before every level, the 'Start level' screen shows which player plays,
the lives that player has left, and the level, such as 1-1.
You start with 3 lives. Each time you die, you lose a life.
When you die without lives left, the game is over for you.
With two players, the players take turns: after a player dies or clears a level,
the other player plays.
Then the next level starts. After the last of the 32 levels, you win the game.
As there is only one level for now, clearing it wins the game.

## The Ardean View

The twist of the game is the Ardean View: how the character perceives the world.
It is the circle around the character.
At each angle, the circle shows the color of the first block
that the character sees in that direction.
The character cannot look behind anything,
and sees 10 blocks far in all directions, whatever the zoom.
Where the character sees nothing, the circle is dark gray.
A horizontal outline is shown in a lighter color than a vertical outline.
The Ardean View sees enemies (purple), crosses (red) and stars (white and light red) too.
Outside of debug mode, these are only shown by the Ardean View.

The Ardean View is the only view: you see the world as the character does.
When you are big, the Ardean View is twice as thick.
In debug mode (press F1), the regular view with the blocks and enemies is shown too,
zoomed out so that the screen is about 20 blocks wide.

## Controls

| Key                          | Action               |
|------------------------------|----------------------|
| Left arrow                   | Walk left            |
| Right arrow                  | Walk right           |
| Space                        | Jump                 |
| Left Shift                   | Run, while walking   |
| F2                           | Zoom in              |
| F3                           | Zoom out             |
| Escape                       | Back to the main menu |
| F1                           | Debug mode on or off: shows the regular view too |

The keys to walk, jump and run, and the up and down keys,
can be changed in the 'Controls' screen of the main menu.

## Rules

- The player is always in the center of the screen
- Jump on an enemy to remove it
- Jump on a shell_enemy or beetle_enemy to make it hide in its shell.
  Touch or jump on the shell to kick it: a sliding shell kills the enemies it hits,
  but also hurts you. Jump on a sliding shell to stop it
- Jump on a flying_shell_enemy to make it lose its wings
- Do not jump on a spike_enemy: that hurts
- Other enemies leap, float, fly, jump out of lava, turn, or throw things at you.
  Lava balls, fire bars and the boss cannot be killed
- At the end of every castle is the boss. Get past it, and it falls into the pit
- Some pipes hold a plant_enemy, that comes out every few seconds.
  You cannot jump on it. It stays in its pipe while you stand next to or on the pipe
- Bump a brick from below to make it disappear
- Bump a question block from below to see what it does.
  Most question blocks only turn into a solid block.
  Some give a cross, or a fire flower if you are big.
  One gives a star
- A cross moves to the right, turns around at walls and falls down
- Some question blocks give an extra life, a green heart, that moves like a cross.
  Touch it to get one more life
- Touch a cross to become twice as tall. You can only grow once
- Fire flowers stay put. When you are big and touch a fire flower,
  you are drawn solid (filled in).
  When you are hit, you stop being solid and stay big
- A star moves to the right, jumping, and turns around at walls.
  Touch it to be invincible for 10 seconds: you flicker bright, other music plays,
  and every enemy you touch dies
- Walking into an enemy kills you. If you are big, you become small instead,
  and are invincible for 5 seconds, while you flicker
- Falling down, into a pit or off the left or right side of the level, kills you
- When you die, you see the regular view for 5 seconds, then the level restarts

## Images

All images are outlines.

| Image                         | Meaning        |
|-------------------------------|----------------|
| Red person                    | You            |
| Orange mushroom with feet     | An enemy       |
| Dark orange square            | Ground         |
| Light red square              | Brick          |
| Yellow square, round corners  | Question block |
| Light brown square            | Hard block     |
| Green outline                 | Pipe           |
