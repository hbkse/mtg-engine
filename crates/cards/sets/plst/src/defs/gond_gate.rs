use crate::helpers::*;
use crate::ids::GOND_GATE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Gond Gate: Gates you control enter untapped.
// {T}: Add {C}.
// {T}: Add one mana of any color that a Gate you control could produce.
pub fn card() -> CardDefinition {
    let gates = || ObjectFilter::permanent().subtype("Gate").you_control();
    CardDefinition::land(GOND_GATE, "Gond Gate")
        .with_subtypes(&["Gate"])
        .with_ability(Ability::Static(StaticAbility::EntersUntapped {
            filter: gates(),
        }))
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::could_produce(gates(), true),
        )))
}
