use crate::helpers::*;
use crate::ids::LYCHGUARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};

// Lychguard: Guardian Protocols — {3}{B}, Sacrifice this creature: Return all legendary creature cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LYCHGUARD, "Lychguard", "{2}{B}", &["Necron"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{3}{B}"), Cost::SacrificeThis],
                vec![],
                Effect::ReturnToHand(Objects::Matching(
                    creature_card_in_your_graveyard().supertype(Supertype::Legendary),
                )),
            )
            .with_text("Guardian Protocols — {3}{B}, Sacrifice this creature: Return all legendary creature cards from your graveyard to your hand."),
        )
}
