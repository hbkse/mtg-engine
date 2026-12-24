use crate::ids::WORD_OF_BINDING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Word of Binding: Tap X target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WORD_OF_BINDING, "Word of Binding", "{X}{B}{B}").spell(
        // Rule 601.2c: exactly X targets.
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::Tap(Objects::EachTarget),
    )
}
