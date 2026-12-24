use crate::ids::KILLING_WAVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Killing Wave: For each creature, its controller sacrifices it unless they pay X life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KILLING_WAVE, "Killing Wave", "{X}{B}").spell(
        vec![],
        // Rules 101.4 / 119.4 / 701.21a: each player in turn chooses what to
        // pay for, then all is paid and the rest sacrificed together.
        Effect::sacrifice_each_unless_pay_life(ObjectFilter::creature(), Amount::X),
    )
}
