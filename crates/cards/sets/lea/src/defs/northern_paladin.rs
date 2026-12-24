use crate::helpers::*;
use crate::ids::NORTHERN_PALADIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Northern Paladin: {W}{W}, {T}: Destroy target black permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NORTHERN_PALADIN,
        "Northern Paladin",
        "{2}{W}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().color(Color::Black),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{W}{W}, {T}: Destroy target black permanent."),
    )
}
