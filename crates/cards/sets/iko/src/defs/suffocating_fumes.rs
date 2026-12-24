use crate::helpers::*;
use crate::ids::SUFFOCATING_FUMES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Suffocating Fumes: Creatures your opponents control get -1/-1 until end of turn.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUFFOCATING_FUMES, "Suffocating Fumes", "{2}{B}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![],
            Effect::Pump {
                what: Objects::Matching(opponents_creatures()),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
        )
}
