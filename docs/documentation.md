---
hide:
  - navigation
  - toc
---

# Documentation

The documentation of the code, generated from the code by
[rustdoc](https://doc.rust-lang.org/rustdoc/):
all types, functions and methods, per module.

[Open the documentation of the code](code/super_ardean_brothers/index.html)

## Class diagram

All structs and enums, per module, and how these relate:
a type that has another type in it (`*--`),
and a type that implements a trait, such as a Bevy `Plugin` (`<|..`).

<!-- The class diagram starts here, created by scripts/create_class_diagram.py -->

```mermaid
classDiagram
    namespace about {
        class AboutPlugin
    }
    namespace ardean_view {
        class ArdeanViewPlugin
    }
    namespace bounce {
        class BouncePlugin
    }
    namespace controls {
        class ControlsPlugin
    }
    namespace debug {
        class DebugPlugin
    }
    namespace enemies {
        class EnemiesPlugin
    }
    namespace game {
        class GamePlayPlugin
    }
    namespace game_over {
        class GameOverPlugin
    }
    namespace game_won {
        class GameWonPlugin
    }
    namespace level_start {
        class LevelStartPlugin
    }
    namespace menu {
        class MenuPlugin
    }
    namespace music {
        class MusicPlugin
    }
    Plugin <|.. AboutPlugin
    Plugin <|.. ArdeanViewPlugin
    Plugin <|.. BouncePlugin
    Plugin <|.. ControlsPlugin
    Plugin <|.. DebugPlugin
    Plugin <|.. EnemiesPlugin
    Plugin <|.. GameOverPlugin
    Plugin <|.. GamePlayPlugin
    Plugin <|.. GameWonPlugin
    Plugin <|.. LevelStartPlugin
    Plugin <|.. MenuPlugin
    Plugin <|.. MusicPlugin
```

```mermaid
classDiagram
    namespace ardean_view {
        class Thing
    }
    namespace enemies {
        class EnemyKind
        class EnemyState
        class Thrown
        class Enemy
        class Throw
    }
    <<enum>> Thing
    <<enum>> EnemyKind
    <<enum>> EnemyState
    <<Component>> Thrown
    <<Component>> Enemy
    <<enum>> Throw
    Enemy *-- EnemyKind
    Enemy *-- EnemyState
    Thing *-- EnemyKind
    Thing *-- Thrown
    Throw *-- Thrown
```

```mermaid
classDiagram
    namespace game {
        class CurrentLevel
    }
    namespace level {
        class Tile
        class Level
    }
    <<Resource>> CurrentLevel
    <<enum>> Tile
    CurrentLevel *-- Level
    Level *-- Tile
```

```mermaid
classDiagram
    namespace controls {
        class Action
        class ActionLine
    }
    <<enum>> Action
    <<Component>> ActionLine
    ActionLine *-- Action
```

```mermaid
classDiagram
    namespace svg {
        class SvgLoader
    }
    AssetLoader <|.. SvgLoader
```

```mermaid
classDiagram
    namespace menu {
        class MenuItem
        class MenuButton
    }
    <<enum>> MenuItem
    <<Component>> MenuButton
    MenuButton *-- MenuItem
```

```mermaid
classDiagram
    namespace plant_enemy {
        class PlantPhase
        class PlantEnemy
    }
    <<enum>> PlantPhase
    <<Component>> PlantEnemy
    PlantEnemy *-- PlantPhase
```

Types that are not related to other types: `AboutText`, `AppState`, `ArdeanView`, `Body`, `BrickSound`, `Cap`, `Contact`, `Controls`, `ControlsScreen`, `Death`, `DeathMusic`, `DeathText`, `DebugMode`, `DebugText`, `ExtraLife`, `ExtraLifeSound`, `FireFlower`, `Flying`, `GameAssets`, `GameOverMusic`, `GameOverSprite`, `GameOverText`, `GameOverTimer`, `GameWonMusic`, `GameWonText`, `GrowSound`, `HitSound`, `Hurt`, `Invincible`, `JourneyDot`, `JourneyLine`, `JourneyPlace`, `KeyBindings`, `Launcher`, `LevelCleared`, `LevelClearedMusic`, `LevelNumber`, `LevelPath`, `LevelStartSprite`, `LevelStartText`, `LevelStartTimer`, `LevelText`, `LivesDisplay`, `LivesImage`, `LivesText`, `MagicMushroom`, `Menu`, `MenuButtons`, `MenuHint`, `MenuPlayer`, `MenuPlayers`, `MenuTitle`, `MovingOutline`, `MovingSprite`, `Music`, `OutlinedText`, `Part`, `Player`, `Players`, `RegularView`, `Role`, `Segment`, `Side`, `Solid`, `Star`, `StarKillSound`, `StarPower`, `StarPowerMusic`, `StepResult`, `StompSound`, `TileCell`, `Track`, `WalkEnemy`.

<!-- The class diagram ends here -->
