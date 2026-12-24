use crate::ids::LIGHTNING_SERPENT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Lightning Serpent: Trample, haste
// This creature enters with X +1/+0 counters on it.
// At the beginning of the end step, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTNING_SERPENT,
        "Lightning Serpent",
        "{X}{R}",
        &["Elemental", "Serpent"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::power_toughness(1, 0),
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("At the beginning of the end step, sacrifice this creature."),
    )
}
