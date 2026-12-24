use crate::helpers::*;
use crate::ids::THRANDUIL_THE_ELVENKING;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thranduil, the Elvenking: Thranduil has all activated abilities of all Elf cards in your graveyard.
// Whenever another legendary Elf you control enters, draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRANDUIL_THE_ELVENKING,
        "Thranduil, the Elvenking",
        "{2}{B}{G}{U}",
        &["Elf", "Noble"],
        5,
        6,
    )
    .legendary()
    // Rule 613.1f: an ability-adding effect.
    .with_ability(Ability::Static(StaticAbility::has_abilities_of(
        ObjectFilter::card_in_graveyard()
            .subtype("Elf")
            .you_control(),
        false,
    )))
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .supertype(Supertype::Legendary)
                    .subtype("Elf")
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::seq(vec![Effect::draw(2), discard(1)]),
        )
        .with_text("Whenever another legendary Elf you control enters, draw two cards, then discard a card."),
    )
}
