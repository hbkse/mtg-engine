use crate::helpers::*;
use crate::ids::BROODSPINNER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Broodspinner: Reach
// When this creature enters, surveil 2.
// {4}{B}{G}, {T}, Sacrifice this creature: Create a number of 1/1 black and green Insect creature tokens with flying equal to the number of card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BROODSPINNER, "Broodspinner", "{B}{G}", &["Spider"], 2, 3)
        .with_keywords(&[Reach])
        .with_ability(
            Ability::when_enters(Effect::surveil(2))
                .with_text("When this creature enters, surveil 2."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}{B}{G}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("dsk", token_ids::INSECT_1_1_BLACK_GREEN_FLYING)),
                    count: card_types_in_your_graveyard(),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("{4}{B}{G}, {T}, Sacrifice this creature: Create a number of 1/1 black and green Insect creature tokens with flying equal to the number of card types among cards in your graveyard."),
        )
}
