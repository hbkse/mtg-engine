use crate::helpers::*;
use crate::ids::JODAHS_CODEX;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jodah's Codex: Domain — {5}, {T}: Draw a card. This ability costs {1} less to activate for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JODAHS_CODEX, "Jodah's Codex", "{5}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::Activated(ActivatedAbility {
                // Rule 602.2b: the reduction applies to the cost's generic mana.
                costs_less: Some(domain()),
                ..ActivatedAbility::new(vec![mana("{5}"), Cost::Tap], vec![], Effect::draw(1))
            })
            .with_text("Domain — {5}, {T}: Draw a card. This ability costs {1} less to activate for each basic land type among lands you control."),
        )
}
