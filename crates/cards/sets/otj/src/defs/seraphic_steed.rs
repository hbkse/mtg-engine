use crate::helpers::*;
use crate::ids::SERAPHIC_STEED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Seraphic Steed: First strike, lifelink
// Whenever this creature attacks while saddled, create a 3/3 white Angel creature token with flying.
// Saddle 4 (Tap any number of other creatures you control with total power 4 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERAPHIC_STEED,
        "Seraphic Steed",
        "{G}{W}",
        &["Unicorn", "Mount"],
        2,
        2,
    )
    .with_keywords(&[FirstStrike, Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::create_tokens(token("otj", token_ids::ANGEL_3_3_WHITE_FLYING), 1),
        )
        .with_text("Whenever this creature attacks while saddled, create a 3/3 white Angel creature token with flying."),
    )
    .with_ability(Ability::saddle(4))
}
