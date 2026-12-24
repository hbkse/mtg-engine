use crate::ids::VODALIAN_SERPENT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Vodalian Serpent: Kicker {2}
// This creature can't attack unless defending player controls an Island.
// If this creature was kicked, it enters with four +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VODALIAN_SERPENT,
        "Vodalian Serpent",
        "{3}{U}",
        &["Serpent"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{2}"))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::permanent().subtype("Island"),
        ),
    }))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: 4.into(),
        condition: Some(Condition::Kicked),
    }))
}
