use crate::helpers::*;
use crate::ids::MAGUS_OF_THE_COFFERS;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Magus of the Coffers: {2}, {T}: Add {B} for each Swamp you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_COFFERS,
        "Magus of the Coffers",
        "{4}{B}",
        &["Human", "Wizard"],
        4,
        4,
    )
    .with_ability(mana_ability(
        vec![mana("{2}"), Cost::Tap],
        Effect::produce(ManaProduce::Per {
            mana: ManaType::Black,
            filter: ObjectFilter::permanent().subtype("Swamp").you_control(),
        }),
    ))
}
