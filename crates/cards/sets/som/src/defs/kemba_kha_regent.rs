use crate::helpers::*;
use crate::ids::KEMBA_KHA_REGENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Kemba, Kha Regent: At the beginning of your upkeep, create a 2/2 white Cat creature token for each Equipment attached to Kemba.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEMBA_KHA_REGENT,
        "Kemba, Kha Regent",
        "{1}{W}{W}",
        &["Cat", "Cleric"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("som", token_ids::CAT_2_2_WHITE),
                count(
                    ObjectFilter::permanent()
                        .subtype("Equipment")
                        .with(Predicate::AttachedTo(Box::new(ObjectFilter::attached_self()))),
                ),
            ),
        )
        .with_text("At the beginning of your upkeep, create a 2/2 white Cat creature token for each Equipment attached to Kemba."),
    )
}
