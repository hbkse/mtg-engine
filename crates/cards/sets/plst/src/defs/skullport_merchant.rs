use crate::helpers::{creatures_you_control, mana, token};
use crate::ids::SKULLPORT_MERCHANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Skullport Merchant: When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// {1}{B}, Sacrifice another creature or a Treasure: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKULLPORT_MERCHANT,
        "Skullport Merchant",
        "{2}{B}",
        &["Dwarf", "Citizen"],
        1,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("afr", token_ids::TREASURE), 1))
            .with_text("When this creature enters, create a Treasure token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().any_of(vec![
                    creatures_you_control().other(),
                    ObjectFilter::permanent().you_control().subtype("Treasure"),
                ])),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}{B}, Sacrifice another creature or a Treasure: Draw a card."),
    )
}
