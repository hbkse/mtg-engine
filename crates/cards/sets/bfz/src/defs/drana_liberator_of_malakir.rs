use crate::helpers::*;
use crate::ids::DRANA_LIBERATOR_OF_MALAKIR;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Drana, Liberator of Malakir: Flying, first strike
// Whenever Drana deals combat damage to a player, put a +1/+1 counter on each attacking creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRANA_LIBERATOR_OF_MALAKIR,
        "Drana, Liberator of Malakir",
        "{1}{B}{B}",
        &["Vampire", "Ally"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            plus_one_counter_on(Objects::Matching(creatures_you_control().attacking())),
        )
        .with_text("Whenever Drana deals combat damage to a player, put a +1/+1 counter on each attacking creature you control."),
    )
}
