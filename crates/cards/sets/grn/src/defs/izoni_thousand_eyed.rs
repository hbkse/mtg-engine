use crate::helpers::*;
use crate::ids::IZONI_THOUSAND_EYED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Izoni, Thousand-Eyed: Undergrowth — When Izoni enters, create a 1/1 black and green Insect creature token for each creature card in your graveyard.
// {B}{G}, Sacrifice another creature: You gain 1 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IZONI_THOUSAND_EYED,
        "Izoni, Thousand-Eyed",
        "{2}{B}{B}{G}{G}",
        &["Elf", "Shaman"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("grn", token_ids::INSECT_1_1_BLACK_GREEN),
            undergrowth(),
        ))
        .with_text("Undergrowth — When Izoni enters, create a 1/1 black and green Insect creature token for each creature card in your graveyard."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}{G}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]),
        )
        .with_text("{B}{G}, Sacrifice another creature: You gain 1 life and draw a card."),
    )
}
