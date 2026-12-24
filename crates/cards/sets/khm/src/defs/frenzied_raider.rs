use crate::ids::FRENZIED_RAIDER;
use mtg_engine_core::ability::{Ability, ActivatedKeyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};

// Frenzied Raider: Whenever you activate a boast ability, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRENZIED_RAIDER,
        "Frenzied Raider",
        "{1}{R}",
        &["Demon", "Berserker"],
        2,
        2,
    )
    .with_ability(
        // Rule 702.142b: boast abilities as a class.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::KeywordAbility(ActivatedKeyword::Boast)),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you activate a boast ability, put a +1/+1 counter on this creature."),
    )
}
