use crate::helpers::*;
use crate::ids::HEMMER_FIXING_WHAT_IS_BROKEN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Hemmer, Fixing What Is Broken: During your turn, Spacecraft you control have hexproof. (They can't be the targets of spells or abilities your opponents control.)
// Whenever Hemmer becomes tapped, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEMMER_FIXING_WHAT_IS_BROKEN,
        "Hemmer, Fixing What Is Broken",
        "{W}{U}",
        &["Aenar", "Artificer"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent()
                .subtype("Spacecraft")
                .you_control(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            loot(),
        )
        .with_text("Whenever Hemmer becomes tapped, draw a card, then discard a card."),
    )
}
