use crate::ids::GOBLIN_BATTLE_JESTER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Battle Jester: Whenever you cast a red spell, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_BATTLE_JESTER,
        "Goblin Battle Jester",
        "{3}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Red)),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Whenever you cast a red spell, target creature can't block this turn."),
    )
}
