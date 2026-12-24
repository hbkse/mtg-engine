use crate::helpers::*;
use crate::ids::COURT_HOMUNCULUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Court Homunculus: This creature gets +1/+1 as long as you control another artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COURT_HOMUNCULUS,
        "Court Homunculus",
        "{W}",
        &["Homunculus"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::as_long_as(
        you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control()
                .other(),
        ),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
