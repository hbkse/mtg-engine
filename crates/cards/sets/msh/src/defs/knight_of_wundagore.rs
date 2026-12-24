use crate::ids::KNIGHT_OF_WUNDAGORE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Knight of Wundagore: Trample
// Whenever you put a +1/+1 counter on another creature, put a +1/+1 counter on this creature. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_WUNDAGORE,
        "Knight of Wundagore",
        "{1}{G}",
        &["Cat", "Knight", "Villain"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::counters_put(
                ObjectFilter::creature().other(),
                CounterKind::PlusOnePlusOne,
                Who::You,
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you put a +1/+1 counter on another creature, put a +1/+1 counter on this creature. This ability triggers only once each turn."),
    )
}
