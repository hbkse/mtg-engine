use crate::ids::WAVE_GOODBYE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Wave Goodbye: Return each creature without a +1/+1 counter on it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WAVE_GOODBYE, "Wave Goodbye", "{2}{U}{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(ObjectFilter::creature().with(
            Predicate::Not(Box::new(Predicate::Counter(CounterKind::PlusOnePlusOne))),
        ))),
    )
}
