use crate::helpers::*;
use crate::ids::FAVORED_HOPLITE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Favored Hoplite: Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature and prevent all damage that would be dealt to it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAVORED_HOPLITE,
        "Favored Hoplite",
        "{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                DamageShield::to(DamageTo::Each(ObjectFilter::attached_self())).effect(),
            ]),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature and prevent all damage that would be dealt to it this turn."),
    )
}
