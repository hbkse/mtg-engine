use crate::ids::DISPLACEMENT_WAVE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Displacement Wave: Return all nonland permanents with mana value X or less to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISPLACEMENT_WAVE, "Displacement Wave", "{X}{U}{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::permanent()
                .not_type(CardType::Land)
                .max_mana_value_amount(Amount::X),
        )),
    )
}
