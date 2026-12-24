use crate::helpers::*;
use crate::ids::BRIDLED_BIGHORN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Bridled Bighorn: Vigilance
// Whenever this creature attacks while saddled, create a 1/1 white Sheep creature token.
// Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIDLED_BIGHORN,
        "Bridled Bighorn",
        "{3}{W}",
        &["Sheep", "Mount"],
        3,
        4,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::create_tokens(token("otj", token_ids::SHEEP_1_1_WHITE), 1),
        )
        .with_text("Whenever this creature attacks while saddled, create a 1/1 white Sheep creature token."),
    )
    .with_ability(Ability::saddle(2))
}
