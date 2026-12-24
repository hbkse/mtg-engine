use crate::helpers::*;
use crate::ids::MAJA_BRETAGARD_PROTECTOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Maja, Bretagard Protector: Other creatures you control get +1/+1.
// Landfall — Whenever a land you control enters, create a 1/1 white Human Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAJA_BRETAGARD_PROTECTOR,
        "Maja, Bretagard Protector",
        "{2}{G}{W}{W}",
        &["Human", "Warrior"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(creatures_you_control().other(), 1, 1))
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::create_tokens(token("khm", token_ids::HUMAN_WARRIOR_1_1_WHITE), 1),
        )
        .with_text("Landfall — Whenever a land you control enters, create a 1/1 white Human Warrior creature token."),
    )
}
