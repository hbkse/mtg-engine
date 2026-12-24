use crate::helpers::*;
use crate::ids::THEORISTS_SANCTUM;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Theorist's Sanctum: ({T}: Add {U}.) As this land enters, you may behold a Jace. If you don't, this land enters tapped. (To behold a Jace, choose a Jace you control or reveal a Jace card from your hand.) {2}{U}, {T}: Empower Jace 2.
pub fn card() -> CardDefinition {
    CardDefinition::land(THEORISTS_SANCTUM, "Theorist's Sanctum")
        .with_subtypes(&["Island"])
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(Ability::Static(StaticAbility::BeholdOrEntersTapped {
            filter: jace(),
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(cost("{2}{U}")), Cost::Tap],
                vec![],
                Effect::empower_jace(2),
            )
            .with_text("{2}{U}, {T}: Empower Jace 2."),
        )
}
