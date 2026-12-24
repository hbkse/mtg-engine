use crate::helpers::*;
use crate::ids::MECHAN_ASSEMBLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mechan Assembler: Whenever another artifact you control enters, create a 2/2 colorless Robot artifact creature token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MECHAN_ASSEMBLER,
        "Mechan Assembler",
        "{4}{U}",
        &["Robot", "Artificer"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::create_tokens(token("eoe", token_ids::ROBOT_2_2_COLORLESS), 1),
        )
        .with_text("Whenever another artifact you control enters, create a 2/2 colorless Robot artifact creature token. This ability triggers only once each turn."),
    )
}
