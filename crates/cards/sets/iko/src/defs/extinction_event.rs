use crate::ids::EXTINCTION_EVENT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Extinction Event: Choose odd or even. Exile each creature with mana value of the chosen quality.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXTINCTION_EVENT, "Extinction Event", "{3}{B}").spell(
        vec![],
        // Rule 608.2d: chosen as it resolves; 202.3: a mana value's parity.
        Effect::ChoiceOf(vec![
            Effect::exile(Objects::Matching(
                ObjectFilter::creature().with(Predicate::ManaValueParity(1)),
            )),
            Effect::exile(Objects::Matching(
                ObjectFilter::creature().even_mana_value(),
            )),
        ]),
    )
}
