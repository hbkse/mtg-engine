use crate::helpers::*;
use crate::ids::ZEALOUS_PERSECUTION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Zealous Persecution: Until end of turn, creatures you control get +1/+1 and creatures your opponents control get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ZEALOUS_PERSECUTION, "Zealous Persecution", "{W}{B}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(1, 1),
            Effect::Pump {
                what: Objects::Matching(opponents_creatures()),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
        ]),
    )
}
