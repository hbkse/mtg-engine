use crate::ids::EXEMPLAR_OF_LIGHT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Exemplar of Light: Flying. Whenever you gain life, put a +1/+1 counter on this creature. Whenever you put one or more +1/+1 counters on this creature, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXEMPLAR_OF_LIGHT,
        "Exemplar of Light",
        "{2}{W}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered(
        Trigger::gains_life(Who::You, false),
        vec![],
        Effect::plus_one_counters_on_self(1),
    ).with_text("Whenever you gain life, put a +1/+1 counter on this creature."))
    .with_ability(Ability::triggered_once_per_turn(
        Trigger::counters_put(ObjectFilter::attached_self(), CounterKind::PlusOnePlusOne, Who::You),
        vec![],
        Effect::draw(1),
    ).with_text("Whenever you put one or more +1/+1 counters on this creature, draw a card. This ability triggers only once each turn."))
}
