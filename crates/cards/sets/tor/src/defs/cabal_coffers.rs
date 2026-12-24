use crate::helpers::*;
use crate::ids::CABAL_COFFERS;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Cabal Coffers: {2}, {T}: Add {B} for each Swamp you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(CABAL_COFFERS, "Cabal Coffers").with_ability(mana_ability(
        vec![mana("{2}"), Cost::Tap],
        Effect::produce(ManaProduce::Per {
            mana: ManaType::Black,
            filter: ObjectFilter::permanent().subtype("Swamp").you_control(),
        }),
    ))
}
