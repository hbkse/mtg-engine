use crate::helpers::*;
use crate::ids::CARRION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;

// Carrion: As an additional cost to cast this spell, sacrifice a creature.
// Create X 0/1 black Insect creature tokens, where X is the sacrificed creature's power.
pub fn card() -> CardDefinition {
    // Scryfall has no token card for it.
    let insect = CardDefinition::creature_token("Insect", &[Color::Black], &["Insect"], 0, 1);
    CardDefinition::instant(CARRION, "Carrion", "{1}{B}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                insect,
                Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalPowerAsLastExisted,
                },
            ),
        )
}
