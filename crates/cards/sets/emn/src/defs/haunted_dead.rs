use crate::helpers::*;
use crate::ids::HAUNTED_DEAD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Haunted Dead: When this creature enters, create a 1/1 white Spirit creature token with flying.
// {1}{B}, Discard two cards: Return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAUNTED_DEAD, "Haunted Dead", "{3}{B}", &["Zombie"], 2, 2)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("emn", token_ids::SPIRIT_1_1_WHITE_FLYING),
                1,
            ))
            .with_text("When this creature enters, create a 1/1 white Spirit creature token with flying."),
        )
        .with_ability(graveyard_ability(
            vec![
                mana("{1}{B}"),
                Cost::discard_cards(ObjectFilter::card_in_hand(), 2, vec![]),
            ],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
            None,
            "{1}{B}, Discard two cards: Return this card from your graveyard to the battlefield tapped.",
        ))
}
