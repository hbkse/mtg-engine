use crate::helpers::*;
use crate::ids::EVANGEL_OF_SYNTHESIS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Evangel of Synthesis: When this creature enters, draw a card, then discard a card.
// As long as you've drawn two or more cards this turn, this creature gets +1/+0 and has menace.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVANGEL_OF_SYNTHESIS,
        "Evangel of Synthesis",
        "{U}{B}",
        &["Phyrexian", "Human", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(draw_then_discard(1, 1))
            .with_text("When this creature enters, draw a card, then discard a card."),
    )
    .with_ability(self_static(
        drawn_two_this_turn(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        drawn_two_this_turn(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Menace)),
        },
    ))
}
