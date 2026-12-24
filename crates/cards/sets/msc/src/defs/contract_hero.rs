use crate::helpers::*;
use crate::ids::CONTRACT_HERO;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Contract Hero: When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Whenever this creature attacks, you may sacrifice an artifact or discard a card. If you do, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CONTRACT_HERO, "Contract Hero", "{2}{R}", &["Human", "Mercenary", "Hero"], 2, 3)
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("msc", token_ids::TREASURE), 1))
            .with_text("When this creature enters, create a Treasure token."),
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::SacrificeOrDiscard {
                sacrifice: ObjectFilter::permanent().with_type(CardType::Artifact),
                discard: ObjectFilter::card_in_hand(),
            },
            then: Some(Box::new(Effect::pump_self(2, 0))),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may sacrifice an artifact or discard a card. If you do, this creature gets +2/+0 until end of turn."),
    )
}
