use crate::helpers::*;
use crate::ids::GAEAS_AVENGER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Gaea's Avenger: Gaea's Avenger's power and toughness are each equal to 1 plus the number of artifacts your opponents control.
pub fn card() -> CardDefinition {
    let artifacts = || {
        Amount::Plus(
            Box::new(count(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
            )),
            1,
        )
    };
    CardDefinition::creature(
        GAEAS_AVENGER,
        "Gaea's Avenger",
        "{1}{G}{G}",
        &["Treefolk"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: artifacts(),
            toughness: artifacts(),
        },
    ))
}
