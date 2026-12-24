use crate::helpers::*;
use crate::ids::BALLISTA_WATCHER_BALLISTA_WIELDER;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Ballista Watcher: {2}{R}, {T}: This creature deals 1 damage to any target.
// Daybound
// // Ballista Wielder: {2}{R}: This creature deals 1 damage to any target. A creature dealt damage this way can't block this turn.
// Nightbound
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALLISTA_WATCHER_BALLISTA_WIELDER,
        "Ballista Watcher",
        "{2}{R}{R}",
        &["Human", "Soldier", "Werewolf"],
        4,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{2}{R}, {T}: This creature deals 1 damage to any target."),
    )
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            BALLISTA_WATCHER_BALLISTA_WIELDER,
            "Ballista Wielder",
            "",
            &["Werewolf"],
            5,
            5,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}")],
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    Effect::damage(1, 0),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::creature(),
                        },
                        Effect::restrict(Objects::Target(0), Restriction::CantBlock),
                    ),
                ]),
            )
            .with_text("{2}{R}: This creature deals 1 damage to any target. A creature dealt damage this way can't block this turn."),
        )
        .with_ability(Ability::nightbound()),
    )
}
