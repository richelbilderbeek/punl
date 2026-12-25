---
hide:
  - navigation
  - toc
---

# Documentation

The documentation of the code, generated from the code by
[rustdoc](https://doc.rust-lang.org/rustdoc/):
all types, functions and methods, per module.

[Open the documentation of the code](code/punl/index.html)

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
    namespace developer {
        class DeveloperPlugin
    }
    namespace enemies {
        class EnemiesPlugin
    }
    namespace enemy_sounds {
        class EnemySoundsPlugin
    }
    namespace flashbang {
        class FlashbangPlugin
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
    namespace spikes {
        class SpikesPlugin
    }
    Plugin <|.. AboutPlugin
    Plugin <|.. ArdeanViewPlugin
    Plugin <|.. BouncePlugin
    Plugin <|.. ControlsPlugin
    Plugin <|.. DeveloperPlugin
    Plugin <|.. EnemiesPlugin
    Plugin <|.. EnemySoundsPlugin
    Plugin <|.. FlashbangPlugin
    Plugin <|.. GameOverPlugin
    Plugin <|.. GamePlayPlugin
    Plugin <|.. GameWonPlugin
    Plugin <|.. LevelStartPlugin
    Plugin <|.. MenuPlugin
    Plugin <|.. MusicPlugin
    Plugin <|.. SpikesPlugin
    click AboutPlugin href "https://richelbilderbeek.github.io/punl/code/punl/about/struct.AboutPlugin.html"
    click ArdeanViewPlugin href "https://richelbilderbeek.github.io/punl/code/punl/ardean_view/struct.ArdeanViewPlugin.html"
    click BouncePlugin href "https://richelbilderbeek.github.io/punl/code/punl/bounce/struct.BouncePlugin.html"
    click ControlsPlugin href "https://richelbilderbeek.github.io/punl/code/punl/controls/struct.ControlsPlugin.html"
    click DeveloperPlugin href "https://richelbilderbeek.github.io/punl/code/punl/developer/struct.DeveloperPlugin.html"
    click EnemiesPlugin href "https://richelbilderbeek.github.io/punl/code/punl/enemies/struct.EnemiesPlugin.html"
    click EnemySoundsPlugin href "https://richelbilderbeek.github.io/punl/code/punl/enemy_sounds/struct.EnemySoundsPlugin.html"
    click FlashbangPlugin href "https://richelbilderbeek.github.io/punl/code/punl/flashbang/struct.FlashbangPlugin.html"
    click GameOverPlugin href "https://richelbilderbeek.github.io/punl/code/punl/game_over/struct.GameOverPlugin.html"
    click GamePlayPlugin href "https://richelbilderbeek.github.io/punl/code/punl/game/struct.GamePlayPlugin.html"
    click GameWonPlugin href "https://richelbilderbeek.github.io/punl/code/punl/game_won/struct.GameWonPlugin.html"
    click LevelStartPlugin href "https://richelbilderbeek.github.io/punl/code/punl/level_start/struct.LevelStartPlugin.html"
    click MenuPlugin href "https://richelbilderbeek.github.io/punl/code/punl/menu/struct.MenuPlugin.html"
    click MusicPlugin href "https://richelbilderbeek.github.io/punl/code/punl/music/struct.MusicPlugin.html"
    click SpikesPlugin href "https://richelbilderbeek.github.io/punl/code/punl/spikes/struct.SpikesPlugin.html"
```

```mermaid
classDiagram
    namespace ardean_view {
        class Thing
    }
    namespace bouncing {
        class BouncerKind
    }
    namespace enemies {
        class EnemyKind
        class EnemyState
        class Enemy
    }
    namespace floating {
        class FloaterKind
    }
    namespace game {
        class WalkEnemy
    }
    namespace walkers {
        class WalkerKind
    }
    <<enum>> Thing
    <<enum>> BouncerKind
    <<enum>> EnemyKind
    <<enum>> EnemyState
    <<Component>> Enemy
    <<enum>> FloaterKind
    <<Component>> WalkEnemy
    <<enum>> WalkerKind
    Enemy *-- EnemyKind
    Enemy *-- EnemyState
    EnemyKind *-- BouncerKind
    EnemyKind *-- FloaterKind
    Thing *-- EnemyKind
    Thing *-- WalkerKind
    WalkEnemy *-- WalkerKind
    click BouncerKind href "https://richelbilderbeek.github.io/punl/code/punl/bouncing/enum.BouncerKind.html"
    click Enemy href "https://richelbilderbeek.github.io/punl/code/punl/enemies/struct.Enemy.html"
    click EnemyKind href "https://richelbilderbeek.github.io/punl/code/punl/enemies/enum.EnemyKind.html"
    click EnemyState href "https://richelbilderbeek.github.io/punl/code/punl/enemies/enum.EnemyState.html"
    click FloaterKind href "https://richelbilderbeek.github.io/punl/code/punl/floating/enum.FloaterKind.html"
    click Thing href "https://richelbilderbeek.github.io/punl/code/punl/ardean_view/enum.Thing.html"
    click WalkEnemy href "https://richelbilderbeek.github.io/punl/code/punl/game/struct.WalkEnemy.html"
    click WalkerKind href "https://richelbilderbeek.github.io/punl/code/punl/walkers/enum.WalkerKind.html"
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
    click CurrentLevel href "https://richelbilderbeek.github.io/punl/code/punl/game/struct.CurrentLevel.html"
    click Level href "https://richelbilderbeek.github.io/punl/code/punl/level/struct.Level.html"
    click Tile href "https://richelbilderbeek.github.io/punl/code/punl/level/enum.Tile.html"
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
    click Action href "https://richelbilderbeek.github.io/punl/code/punl/controls/enum.Action.html"
    click ActionLine href "https://richelbilderbeek.github.io/punl/code/punl/controls/struct.ActionLine.html"
```

```mermaid
classDiagram
    namespace svg {
        class SvgLoader
    }
    AssetLoader <|.. SvgLoader
    click SvgLoader href "https://richelbilderbeek.github.io/punl/code/punl/svg/struct.SvgLoader.html"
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
    click MenuButton href "https://richelbilderbeek.github.io/punl/code/punl/menu/struct.MenuButton.html"
    click MenuItem href "https://richelbilderbeek.github.io/punl/code/punl/menu/enum.MenuItem.html"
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
    click PlantEnemy href "https://richelbilderbeek.github.io/punl/code/punl/plant_enemy/struct.PlantEnemy.html"
    click PlantPhase href "https://richelbilderbeek.github.io/punl/code/punl/plant_enemy/enum.PlantPhase.html"
```

```mermaid
classDiagram
    namespace spikes {
        class SpikeDirection
        class Spike
    }
    <<enum>> SpikeDirection
    <<Component>> Spike
    Spike *-- SpikeDirection
    click Spike href "https://richelbilderbeek.github.io/punl/code/punl/spikes/struct.Spike.html"
    click SpikeDirection href "https://richelbilderbeek.github.io/punl/code/punl/spikes/enum.SpikeDirection.html"
```

Types that are not related to other types: [`AboutText`](https://richelbilderbeek.github.io/punl/code/punl/about/struct.AboutText.html), [`AppState`](https://richelbilderbeek.github.io/punl/code/punl/app_state/enum.AppState.html), [`ArdeanView`](https://richelbilderbeek.github.io/punl/code/punl/ardean_view/struct.ArdeanView.html), [`Body`](https://richelbilderbeek.github.io/punl/code/punl/physics/struct.Body.html), [`Cap`](https://richelbilderbeek.github.io/punl/code/punl/key_text/enum.Cap.html), [`Compartment`](https://richelbilderbeek.github.io/punl/code/punl/floating/enum.Compartment.html), [`Contact`](https://richelbilderbeek.github.io/punl/code/punl/physics/enum.Contact.html), [`Controls`](https://richelbilderbeek.github.io/punl/code/punl/physics/struct.Controls.html), [`ControlsScreen`](https://richelbilderbeek.github.io/punl/code/punl/controls/struct.ControlsScreen.html), [`Cross`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.Cross.html), [`Death`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.Death.html), [`DeathMusic`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.DeathMusic.html), [`DeathText`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.DeathText.html), [`DeveloperMode`](https://richelbilderbeek.github.io/punl/code/punl/developer/struct.DeveloperMode.html), [`DeveloperText`](https://richelbilderbeek.github.io/punl/code/punl/developer/struct.DeveloperText.html), [`EnemySound`](https://richelbilderbeek.github.io/punl/code/punl/enemy_sounds/struct.EnemySound.html), [`ExtraLife`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.ExtraLife.html), [`ExtraLifeSound`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.ExtraLifeSound.html), [`Flashbang`](https://richelbilderbeek.github.io/punl/code/punl/flashbang/struct.Flashbang.html), [`FlashbangDisplay`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.FlashbangDisplay.html), [`FlashbangHold`](https://richelbilderbeek.github.io/punl/code/punl/flashbang/struct.FlashbangHold.html), [`FlashbangShown`](https://richelbilderbeek.github.io/punl/code/punl/flashbang/struct.FlashbangShown.html), [`FlashbangSound`](https://richelbilderbeek.github.io/punl/code/punl/flashbang/struct.FlashbangSound.html), [`FlashbangText`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.FlashbangText.html), [`FlashbangTime`](https://richelbilderbeek.github.io/punl/code/punl/flashbang/struct.FlashbangTime.html), [`Flying`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.Flying.html), [`GameAssets`](https://richelbilderbeek.github.io/punl/code/punl/assets/struct.GameAssets.html), [`GameMode`](https://richelbilderbeek.github.io/punl/code/punl/flashbang/enum.GameMode.html), [`GameOverMusic`](https://richelbilderbeek.github.io/punl/code/punl/game_over/struct.GameOverMusic.html), [`GameOverSprite`](https://richelbilderbeek.github.io/punl/code/punl/game_over/struct.GameOverSprite.html), [`GameOverText`](https://richelbilderbeek.github.io/punl/code/punl/game_over/struct.GameOverText.html), [`GameOverTimer`](https://richelbilderbeek.github.io/punl/code/punl/game_over/struct.GameOverTimer.html), [`GameWonMusic`](https://richelbilderbeek.github.io/punl/code/punl/game_won/struct.GameWonMusic.html), [`GameWonText`](https://richelbilderbeek.github.io/punl/code/punl/game_won/struct.GameWonText.html), [`GroundEdges`](https://richelbilderbeek.github.io/punl/code/punl/assets/struct.GroundEdges.html), [`GrowSound`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.GrowSound.html), [`HitSound`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.HitSound.html), [`Hurt`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.Hurt.html), [`Invincible`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.Invincible.html), [`JourneyDot`](https://richelbilderbeek.github.io/punl/code/punl/level_start/struct.JourneyDot.html), [`JourneyLine`](https://richelbilderbeek.github.io/punl/code/punl/level_start/struct.JourneyLine.html), [`JourneyPlace`](https://richelbilderbeek.github.io/punl/code/punl/level_start/struct.JourneyPlace.html), [`KeyBindings`](https://richelbilderbeek.github.io/punl/code/punl/controls/struct.KeyBindings.html), [`LevelCleared`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.LevelCleared.html), [`LevelClearedMusic`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.LevelClearedMusic.html), [`LevelNumber`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.LevelNumber.html), [`LevelPath`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.LevelPath.html), [`LevelStartSprite`](https://richelbilderbeek.github.io/punl/code/punl/level_start/struct.LevelStartSprite.html), [`LevelStartText`](https://richelbilderbeek.github.io/punl/code/punl/level_start/struct.LevelStartText.html), [`LevelStartTimer`](https://richelbilderbeek.github.io/punl/code/punl/level_start/struct.LevelStartTimer.html), [`LevelText`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.LevelText.html), [`LivesDisplay`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.LivesDisplay.html), [`LivesImage`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.LivesImage.html), [`LivesText`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.LivesText.html), [`LyingDown`](https://richelbilderbeek.github.io/punl/code/punl/walkers/struct.LyingDown.html), [`MakesSound`](https://richelbilderbeek.github.io/punl/code/punl/enemy_sounds/struct.MakesSound.html), [`Menu`](https://richelbilderbeek.github.io/punl/code/punl/menu/struct.Menu.html), [`MenuButtons`](https://richelbilderbeek.github.io/punl/code/punl/menu/struct.MenuButtons.html), [`MenuHint`](https://richelbilderbeek.github.io/punl/code/punl/menu/struct.MenuHint.html), [`MenuPlayer`](https://richelbilderbeek.github.io/punl/code/punl/menu/struct.MenuPlayer.html), [`MenuPlayers`](https://richelbilderbeek.github.io/punl/code/punl/menu/struct.MenuPlayers.html), [`MenuTitle`](https://richelbilderbeek.github.io/punl/code/punl/menu/struct.MenuTitle.html), [`MovingOutline`](https://richelbilderbeek.github.io/punl/code/punl/enemies/struct.MovingOutline.html), [`MovingSprite`](https://richelbilderbeek.github.io/punl/code/punl/enemies/enum.MovingSprite.html), [`Music`](https://richelbilderbeek.github.io/punl/code/punl/music/struct.Music.html), [`NewEnemy`](https://richelbilderbeek.github.io/punl/code/punl/level_start/struct.NewEnemy.html), [`OutlinedText`](https://richelbilderbeek.github.io/punl/code/punl/svg/struct.OutlinedText.html), [`Part`](https://richelbilderbeek.github.io/punl/code/punl/key_text/enum.Part.html), [`Player`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.Player.html), [`Players`](https://richelbilderbeek.github.io/punl/code/punl/players/struct.Players.html), [`PlingSound`](https://richelbilderbeek.github.io/punl/code/punl/developer/struct.PlingSound.html), [`RegularView`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.RegularView.html), [`Role`](https://richelbilderbeek.github.io/punl/code/punl/bounce/enum.Role.html), [`Segment`](https://richelbilderbeek.github.io/punl/code/punl/outline/struct.Segment.html), [`Side`](https://richelbilderbeek.github.io/punl/code/punl/ardean_view/enum.Side.html), [`Spikes`](https://richelbilderbeek.github.io/punl/code/punl/walkers/struct.Spikes.html), [`StepResult`](https://richelbilderbeek.github.io/punl/code/punl/physics/struct.StepResult.html), [`StompSound`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.StompSound.html), [`ThickSkin`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.ThickSkin.html), [`TileCell`](https://richelbilderbeek.github.io/punl/code/punl/assets/struct.TileCell.html), [`Track`](https://richelbilderbeek.github.io/punl/code/punl/game/struct.Track.html), [`TwoDView`](https://richelbilderbeek.github.io/punl/code/punl/developer/struct.TwoDView.html), [`Typed`](https://richelbilderbeek.github.io/punl/code/punl/developer/struct.Typed.html), [`WorldName`](https://richelbilderbeek.github.io/punl/code/punl/level_start/struct.WorldName.html), [`WorldOfArde`](https://richelbilderbeek.github.io/punl/code/punl/level_start/struct.WorldOfArde.html).

Modules: [`about`](https://richelbilderbeek.github.io/punl/code/punl/about/index.html), [`app_state`](https://richelbilderbeek.github.io/punl/code/punl/app_state/index.html), [`ardean_view`](https://richelbilderbeek.github.io/punl/code/punl/ardean_view/index.html), [`assets`](https://richelbilderbeek.github.io/punl/code/punl/assets/index.html), [`bounce`](https://richelbilderbeek.github.io/punl/code/punl/bounce/index.html), [`bouncing`](https://richelbilderbeek.github.io/punl/code/punl/bouncing/index.html), [`controls`](https://richelbilderbeek.github.io/punl/code/punl/controls/index.html), [`developer`](https://richelbilderbeek.github.io/punl/code/punl/developer/index.html), [`enemies`](https://richelbilderbeek.github.io/punl/code/punl/enemies/index.html), [`enemy_sounds`](https://richelbilderbeek.github.io/punl/code/punl/enemy_sounds/index.html), [`flashbang`](https://richelbilderbeek.github.io/punl/code/punl/flashbang/index.html), [`floating`](https://richelbilderbeek.github.io/punl/code/punl/floating/index.html), [`game`](https://richelbilderbeek.github.io/punl/code/punl/game/index.html), [`game_over`](https://richelbilderbeek.github.io/punl/code/punl/game_over/index.html), [`game_won`](https://richelbilderbeek.github.io/punl/code/punl/game_won/index.html), [`key_text`](https://richelbilderbeek.github.io/punl/code/punl/key_text/index.html), [`level`](https://richelbilderbeek.github.io/punl/code/punl/level/index.html), [`level_start`](https://richelbilderbeek.github.io/punl/code/punl/level_start/index.html), [`menu`](https://richelbilderbeek.github.io/punl/code/punl/menu/index.html), [`music`](https://richelbilderbeek.github.io/punl/code/punl/music/index.html), [`outline`](https://richelbilderbeek.github.io/punl/code/punl/outline/index.html), [`physics`](https://richelbilderbeek.github.io/punl/code/punl/physics/index.html), [`plant_enemy`](https://richelbilderbeek.github.io/punl/code/punl/plant_enemy/index.html), [`players`](https://richelbilderbeek.github.io/punl/code/punl/players/index.html), [`spikes`](https://richelbilderbeek.github.io/punl/code/punl/spikes/index.html), [`svg`](https://richelbilderbeek.github.io/punl/code/punl/svg/index.html), [`walkers`](https://richelbilderbeek.github.io/punl/code/punl/walkers/index.html).

<!-- The class diagram ends here -->
