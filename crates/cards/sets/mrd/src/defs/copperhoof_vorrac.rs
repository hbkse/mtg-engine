use crate::helpers::*;
use crate::ids::COPPERHOOF_VORRAC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Copperhoof Vorrac: This creature gets +1/+1 for each untapped permanent your opponents control.
pub fn card() -> CardDefinition {
    let untapped = || count(ObjectFilter::permanent().tapped(false).opponent_controls());
    CardDefinition::creature(
        COPPERHOOF_VORRAC,
        "Copperhoof Vorrac",
        "{3}{G}{G}",
        &["Boar", "Beast"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: untapped(),
        toughness: untapped(),
    }))
}
