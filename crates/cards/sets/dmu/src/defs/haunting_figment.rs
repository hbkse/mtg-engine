use crate::helpers::*;
use crate::ids::HAUNTING_FIGMENT;
use mtg_engine_core::ability::{Keyword::Vigilance, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Haunting Figment: Vigilance
// This creature can't be blocked as long as you've cast an instant or sorcery spell this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAUNTING_FIGMENT,
        "Haunting Figment",
        "{1}{U}",
        &["Illusion"],
        2,
        1,
    )
    .with_keywords(&[Vigilance])
    .with_ability(self_static(
        Condition::happened_this_turn(EventFilter::cast(Who::You, instant_or_sorcery_spell())),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
