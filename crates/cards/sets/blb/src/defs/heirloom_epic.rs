use crate::ids::HEIRLOOM_EPIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;

// Heirloom Epic: {4}, {T}: Draw a card. For each mana in this ability's activation cost, you may tap an untapped creature you control rather than pay that mana. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HEIRLOOM_EPIC, "Heirloom Epic", "{1}")
        .with_subtypes(&["Book"])
        .with_ability(
            // Rule 602.1e.
            Ability::activated_sorcery(
                vec![
                    Cost::Mana(ManaCost::parse("{4}").unwrap()),
                    Cost::Tap,
                    Cost::MayTapCreaturesForMana,
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{4}, {T}: Draw a card. For each mana in this ability's activation cost, you may tap an untapped creature you control rather than pay that mana. Activate only as a sorcery."),
        )
}
