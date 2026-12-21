# Documentation

The documentation of the code, generated from the code by
[rustdoc](https://doc.rust-lang.org/rustdoc/):
all types, functions and methods, per module.

[Open the documentation of the code](code/super_ardean_brothers/index.html)

## Class diagram

All structs and enums, per module, and how these relate:
a type that has another type in it (`*--`),
and a type that implements a trait, such as a Bevy `Plugin` (`<|..`).
Rust has no inheritance: implementing a trait is the closest to it.

<!-- The class diagram starts here, created by scripts/create_class_diagram.py -->

```mermaid
classDiagram
    namespace about {
        class AboutText
        class AboutPlugin
    }
    namespace app_state {
        class AppState
    }
    namespace ardean_view {
        class Side
        class Thing
        class ArdeanView
        class ArdeanViewPlugin
    }
    namespace assets {
        class GameAssets
        class TileCell
    }
    namespace controls {
        class Action
        class KeyBindings
        class ControlsScreen
        class ActionLine
        class ControlsPlugin
    }
    namespace debug {
        class DebugMode
        class DebugText
        class DebugPlugin
    }
    namespace enemies {
        class EnemyKind
        class EnemyState
        class Thrown
        class Enemy
        class Launcher
        class MovingSprite
        class MovingOutline
        class EnemiesPlugin
        class Throw
    }
    namespace game {
        class RegularView
        class Player
        class Track
        class Death
        class LevelCleared
        class LevelClearedMusic
        class DeathText
        class DeathMusic
        class BrickSound
        class Hurt
        class StompSound
        class GrowSound
        class HitSound
        class Invincible
        class StarPower
        class StarPowerMusic
        class StarKillSound
        class Cross
        class Star
        class WalkEnemy
        class CurrentLevel
        class LevelPath
        class LevelNumber
        class GamePlayPlugin
        class Flying
        class ExtraLife
        class ExtraLifeSound
        class FireFlower
        class Solid
    }
    namespace game_over {
        class GameOverText
        class GameOverMusic
        class GameOverSprite
        class GameOverTimer
        class GameOverPlugin
    }
    namespace game_won {
        class GameWonText
        class GameWonMusic
        class GameWonPlugin
    }
    namespace key_text {
        class Part
        class Cap
    }
    namespace level {
        class Tile
        class Level
    }
    namespace level_start {
        class LevelStartText
        class LevelStartSprite
        class JourneyLine
        class JourneyDot
        class JourneyPlace
        class LevelStartTimer
        class LevelStartPlugin
    }
    namespace menu {
        class MenuItem
        class Menu
        class MenuPlayer
        class MenuHint
        class MenuPlayers
        class MenuButtons
        class MenuTitle
        class MenuButton
        class MenuPlugin
    }
    namespace music {
        class Music
        class MusicPlugin
    }
    namespace outline {
        class Segment
    }
    namespace physics {
        class Body
        class StepResult
        class Controls
        class Contact
    }
    namespace plant_enemy {
        class PlantPhase
        class PlantEnemy
    }
    namespace players {
        class Players
    }
    namespace svg {
        class OutlinedText
        class SvgLoader
    }
    <<Component>> AboutText
    <<States>> AppState
    <<enum>> Side
    <<enum>> Thing
    <<Component>> ArdeanView
    <<Resource>> GameAssets
    <<Component>> TileCell
    <<enum>> Action
    <<Resource>> KeyBindings
    <<Resource>> ControlsScreen
    <<Component>> ActionLine
    <<Resource>> DebugMode
    <<Component>> DebugText
    <<enum>> EnemyKind
    <<enum>> EnemyState
    <<Component>> Thrown
    <<Component>> Enemy
    <<Component>> Launcher
    <<enum>> MovingSprite
    <<Component>> MovingOutline
    <<enum>> Throw
    <<Component>> RegularView
    <<Component>> Player
    <<Component>> Track
    <<Resource>> Death
    <<Resource>> LevelCleared
    <<Component>> LevelClearedMusic
    <<Component>> DeathText
    <<Component>> DeathMusic
    <<Component>> BrickSound
    <<Component>> Hurt
    <<Component>> StompSound
    <<Component>> GrowSound
    <<Component>> HitSound
    <<Component>> Invincible
    <<Component>> StarPower
    <<Component>> StarPowerMusic
    <<Component>> StarKillSound
    <<Component>> Cross
    <<Component>> Star
    <<Component>> WalkEnemy
    <<Resource>> CurrentLevel
    <<Resource>> LevelPath
    <<Resource>> LevelNumber
    <<Component>> Flying
    <<Component>> ExtraLife
    <<Component>> ExtraLifeSound
    <<Component>> FireFlower
    <<Component>> Solid
    <<Component>> GameOverText
    <<Component>> GameOverMusic
    <<Component>> GameOverSprite
    <<Resource>> GameOverTimer
    <<Component>> GameWonText
    <<Component>> GameWonMusic
    <<Component>> Part
    <<enum>> Cap
    <<enum>> Tile
    <<Component>> LevelStartText
    <<Component>> LevelStartSprite
    <<Component>> JourneyLine
    <<Component>> JourneyDot
    <<Component>> JourneyPlace
    <<Resource>> LevelStartTimer
    <<enum>> MenuItem
    <<Resource>> Menu
    <<Component>> MenuPlayer
    <<Component>> MenuHint
    <<Component>> MenuPlayers
    <<Component>> MenuButtons
    <<Component>> MenuTitle
    <<Component>> MenuButton
    <<Component>> Music
    <<Component>> Body
    <<enum>> Contact
    <<enum>> PlantPhase
    <<Component>> PlantEnemy
    <<Resource>> Players
    <<Component>> OutlinedText
    ActionLine *-- Action
    AssetLoader <|.. SvgLoader
    CurrentLevel *-- Level
    Enemy *-- EnemyKind
    Enemy *-- EnemyState
    Level *-- Tile
    MenuButton *-- MenuItem
    PlantEnemy *-- PlantPhase
    Plugin <|.. AboutPlugin
    Plugin <|.. ArdeanViewPlugin
    Plugin <|.. ControlsPlugin
    Plugin <|.. DebugPlugin
    Plugin <|.. EnemiesPlugin
    Plugin <|.. GameOverPlugin
    Plugin <|.. GamePlayPlugin
    Plugin <|.. GameWonPlugin
    Plugin <|.. LevelStartPlugin
    Plugin <|.. MenuPlugin
    Plugin <|.. MusicPlugin
    Thing *-- EnemyKind
    Thing *-- Thrown
    Throw *-- Thrown
```

<!-- The class diagram ends here -->
