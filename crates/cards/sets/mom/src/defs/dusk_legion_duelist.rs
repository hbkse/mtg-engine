use crate::ids::DUSK_LEGION_DUELIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Dusk Legion Duelist: Vigilance
// Whenever one or more +1/+1 counters are put on this creature, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSK_LEGION_DUELIST,
        "Dusk Legion Duelist",
        "{1}{W}",
        &["Vampire", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::counters_put(
                ObjectFilter::attached_self(),
                CounterKind::PlusOnePlusOne,
                Who::Any,
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more +1/+1 counters are put on this creature, draw a card. This ability triggers only once each turn."),
    )
}
