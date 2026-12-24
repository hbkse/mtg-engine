use crate::helpers::*;
use crate::ids::THE_GREAT_MOUND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// The Great Mound: {T}: Add {C}.
// {3}, {T}: Create a tapped Vibranium token. (It's an artifact with indestructible and "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// {6}, {T}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(THE_GREAT_MOUND, "The Great Mound")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("msc", token_ids::VIBRANIUM), 1).tapped(),
            )
            .with_text("{3}, {T}: Create a tapped Vibranium token."),
        )
        .with_ability(
            Ability::activated(vec![mana("{6}"), Cost::Tap], vec![], Effect::draw(1))
                .with_text("{6}, {T}: Draw a card."),
        )
}
