use crate::ids::FORCED_MARCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Forced March: Destroy all creatures with mana value X or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORCED_MARCH, "Forced March", "{X}{B}{B}{B}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().max_mana_value_amount(Amount::X),
        )),
    )
}
