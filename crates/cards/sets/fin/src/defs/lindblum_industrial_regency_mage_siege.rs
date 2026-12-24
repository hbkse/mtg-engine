use crate::helpers::*;
use crate::ids::LINDBLUM_INDUSTRIAL_REGENCY_MAGE_SIEGE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Lindblum, Industrial Regency: This land enters tapped.
// {T}: Add {R}.
// // Mage Siege: Create a 0/1 black Wizard creature token with "Whenever you cast a noncreature spell, this token deals 1 damage to each opponent."
pub fn card() -> CardDefinition {
    CardDefinition::land(
        LINDBLUM_INDUSTRIAL_REGENCY_MAGE_SIEGE,
        "Lindblum, Industrial Regency",
    )
    .with_subtypes(&["Town"])
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::tap_for_mana(ManaType::Red))
    .with_adventure(
        CardDefinition::instant(
            LINDBLUM_INDUSTRIAL_REGENCY_MAGE_SIEGE,
            "Mage Siege",
            "{2}{R}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::create_tokens(token("fin", token_ids::WIZARD_0_1_BLACK), 1),
        ),
    )
}
