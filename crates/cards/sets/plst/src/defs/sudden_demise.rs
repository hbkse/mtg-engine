use crate::ids::SUDDEN_DEMISE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sudden Demise: Choose a color. Sudden Demise deals X damage to each creature of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUDDEN_DEMISE, "Sudden Demise", "{X}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseColor,
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().chosen_color()),
                amount: Amount::X,
            },
        ]),
    )
}
