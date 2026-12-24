use crate::helpers::*;
use crate::ids::WAR_WING_SIREN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// War-Wing Siren: Flying
// Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAR_WING_SIREN,
        "War-Wing Siren",
        "{2}{U}",
        &["Siren", "Soldier"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature."),
    )
}
