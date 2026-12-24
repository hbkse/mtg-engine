use crate::helpers::*;
use crate::ids::CRASH_OF_RHINO_BEETLES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crash of Rhino Beetles: Trample
// This creature gets +10/+10 as long as you control ten or more lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRASH_OF_RHINO_BEETLES,
        "Crash of Rhino Beetles",
        "{4}{G}",
        &["Insect"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(self_static(
        control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 10),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(10),
            toughness: Amount::Fixed(10),
        },
    ))
}
