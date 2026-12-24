use crate::helpers::*;
use crate::ids::CONCEITED_WITCH_PRICE_OF_BEAUTY;
use crate::token_ids::WICKED;
use mtg_engine_core::ability::Keyword::Menace;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Conceited Witch: Menace (This creature can't be blocked except by two or more creatures.)
// // Price of Beauty: Create a Wicked Role token attached to target creature you control. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONCEITED_WITCH_PRICE_OF_BEAUTY,
        "Conceited Witch",
        "{2}{B}",
        &["Human", "Warlock"],
        2,
        3,
    )
    .with_keywords(&[Menace])
    .with_adventure(
        CardDefinition::sorcery(CONCEITED_WITCH_PRICE_OF_BEAUTY, "Price of Beauty", "{B}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                create_role(WICKED, Objects::Target(0)),
            ),
    )
}
