use crate::helpers::*;
use crate::ids::WESTERN_PALADIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Western Paladin: {B}{B}, {T}: Destroy target white creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WESTERN_PALADIN,
        "Western Paladin",
        "{2}{B}{B}",
        &["Phyrexian", "Zombie", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{B}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::White),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{B}{B}, {T}: Destroy target white creature."),
    )
}
