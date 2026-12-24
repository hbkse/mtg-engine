use crate::helpers::*;
use crate::ids::STRANDS_OF_NIGHT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Strands of Night: {B}{B}, Pay 2 life, Sacrifice a Swamp: Return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STRANDS_OF_NIGHT, "Strands of Night", "{2}{B}{B}").with_ability(
        Ability::activated(
            vec![
                mana("{B}{B}"),
                Cost::PayLife(2),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Swamp").you_control()),
            ],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("{B}{B}, Pay 2 life, Sacrifice a Swamp: Return target creature card from your graveyard to the battlefield."),
    )
}
