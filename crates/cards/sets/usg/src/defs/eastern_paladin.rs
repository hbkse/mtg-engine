use crate::helpers::*;
use crate::ids::EASTERN_PALADIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eastern Paladin: {B}{B}, {T}: Destroy target green creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EASTERN_PALADIN,
        "Eastern Paladin",
        "{2}{B}{B}",
        &["Phyrexian", "Zombie", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{B}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::Green),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{B}{B}, {T}: Destroy target green creature."),
    )
}
