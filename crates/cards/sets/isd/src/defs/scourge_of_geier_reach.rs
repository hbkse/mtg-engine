use crate::helpers::*;
use crate::ids::SCOURGE_OF_GEIER_REACH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Scourge of Geier Reach: This creature gets +1/+1 for each creature your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCOURGE_OF_GEIER_REACH,
        "Scourge of Geier Reach",
        "{3}{R}{R}",
        &["Elemental"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(ObjectFilter::creature().opponent_controls()),
        toughness: count(ObjectFilter::creature().opponent_controls()),
    }))
}
