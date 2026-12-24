use crate::ids::BARON_HELMUT_ZEMO;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Together};

// Baron Helmut Zemo: Whenever you cast a black spell from your hand, Baron Helmut Zemo connives.
// Boast — Exile any number of black cards from your graveyard with fifteen or more black mana symbols among their mana costs: Copy those exiled cards. You may cast up to three of the copies without paying their mana costs. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARON_HELMUT_ZEMO,
        "Baron Helmut Zemo",
        "{B}{B}{B}",
        &["Human", "Noble", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Black).cast_from_hand()),
            vec![],
            Effect::connive(),
        )
        .with_text("Whenever you cast a black spell from your hand, Baron Helmut Zemo connives."),
    )
    .with_ability(
        // Rules 118.3 / 602.2b, 107.4; 707.12 / 608.2g.
        Ability::boast(
            vec![Cost::ExileAnyNumber {
                filter: ObjectFilter::card_in_graveyard()
                    .you_own()
                    .color(Color::Black),
                together: vec![Together::ManaSymbolsAtLeast {
                    color: Color::Black,
                    n: 15,
                }],
            }],
            vec![],
            Effect::cast_copies_free(Objects::ExiledForCost, 3),
        )
        .with_text("Boast — Exile any number of black cards from your graveyard with fifteen or more black mana symbols among their mana costs: Copy those exiled cards. You may cast up to three of the copies without paying their mana costs."),
    )
}
