use crate::helpers::*;
use crate::ids::SWORDSWORN_CAVALIER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::{Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Swordsworn Cavalier: This creature has first strike as long as another Knight entered the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWORDSWORN_CAVALIER,
        "Swordsworn Cavalier",
        "{1}{W}",
        &["Human", "Knight"],
        3,
        1,
    )
    .with_ability(self_static(
        Condition::happened_this_turn(
            EventFilter::enters(ObjectFilter::permanent().subtype("Knight").other())
                .with(EventPredicate::ControlledThen(Who::You)),
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
