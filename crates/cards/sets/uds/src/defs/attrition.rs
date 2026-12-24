use crate::helpers::*;
use crate::ids::ATTRITION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Attrition: {B}, Sacrifice a creature: Destroy target nonblack creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ATTRITION, "Attrition", "{1}{B}{B}").with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{B}, Sacrifice a creature: Destroy target nonblack creature."),
    )
}
