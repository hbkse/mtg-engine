use crate::ids::EXPEL_THE_INTERLOPERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Expel the Interlopers: Choose a number between 0 and 10. Destroy all creatures with power greater than or equal to the chosen number.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPEL_THE_INTERLOPERS, "Expel the Interlopers", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseNumber {
                min: 0,
                max: Some(Amount::Fixed(10)),
            },
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().min_power_amount(Amount::ChosenNumber),
            )),
        ]),
    )
}
