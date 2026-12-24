use crate::helpers::*;
use crate::ids::RIBBONS_OF_THE_REIKAI;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Ribbons of the Reikai: Draw a card for each Spirit you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RIBBONS_OF_THE_REIKAI, "Ribbons of the Reikai", "{4}{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(ObjectFilter::permanent().subtype("Spirit").you_control()),
            },
        )
}
