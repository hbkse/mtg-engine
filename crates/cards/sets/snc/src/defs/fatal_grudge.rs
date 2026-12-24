use crate::helpers::*;
use crate::ids::FATAL_GRUDGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Fatal Grudge: As an additional cost to cast this spell, sacrifice a nonland permanent.
// Each opponent chooses a permanent they control that shares a card type with the sacrificed permanent and sacrifices it.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FATAL_GRUDGE, "Fatal Grudge", "{B}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            nonland_permanent(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::permanent().shares(
                        SharedQuality::CardType,
                        ObjectFilter::permanent().among(Objects::PaidForCost),
                    ),
                    count: Amount::Fixed(1),
                },
                Effect::draw(1),
            ]),
        )
}
