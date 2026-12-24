use crate::helpers::*;
use crate::ids::GOLDMAW_CHAMPION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Goldmaw Champion: Boast — {1}{W}: Tap target creature. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLDMAW_CHAMPION,
        "Goldmaw Champion",
        "{2}{W}",
        &["Dwarf", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::boast(
            vec![mana("{1}{W}")],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Boast — {1}{W}: Tap target creature."),
    )
}
