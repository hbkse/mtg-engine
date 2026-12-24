use crate::helpers::*;
use crate::ids::KAVARON_TURBODRONE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::TargetSpec;

// Kavaron Turbodrone: {T}: Target creature you control gets +1/+1 and gains haste until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAVARON_TURBODRONE,
        "Kavaron Turbodrone",
        "{2}{R}",
        &["Robot", "Scout"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![TargetSpec::creature().you_control()],
            pump_and_grant(0, 1, 1, Keyword::Haste),
        )
        .with_text("{T}: Target creature you control gets +1/+1 and gains haste until end of turn. Activate only as a sorcery."),
    )
}
