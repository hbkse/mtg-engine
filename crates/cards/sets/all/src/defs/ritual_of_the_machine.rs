use crate::helpers::*;
use crate::ids::RITUAL_OF_THE_MACHINE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ritual of the Machine: As an additional cost to cast this spell, sacrifice a creature.
// Gain control of target nonartifact, nonblack creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RITUAL_OF_THE_MACHINE, "Ritual of the Machine", "{2}{B}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .not_type(CardType::Artifact)
                    .not_color(Color::Black),
            )],
            Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
}
