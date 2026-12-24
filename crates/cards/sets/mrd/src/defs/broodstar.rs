use crate::helpers::*;
use crate::ids::BROODSTAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;

// Broodstar: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Flying
// Broodstar's power and toughness are each equal to the number of artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BROODSTAR, "Broodstar", "{8}{U}{U}", &["Beast"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Affinity(artifact()))
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: artifacts_you_control(),
                toughness: artifacts_you_control(),
            },
        ))
}
