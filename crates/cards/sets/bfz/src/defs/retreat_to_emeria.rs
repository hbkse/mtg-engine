use crate::helpers::*;
use crate::ids::RETREAT_TO_EMERIA;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Retreat to Emeria: Landfall — Whenever a land you control enters, choose one —
// • Create a 1/1 white Kor Ally creature token.
// • Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RETREAT_TO_EMERIA, "Retreat to Emeria", "{3}{W}").with_ability(
        Ability::triggered_modal(
            landfall(),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("bfz", token_ids::KOR_ALLY), 1),
                ),
                (vec![], pump_team(1, 1)),
            ],
            false,
        )
        .with_text("Landfall — Whenever a land you control enters, choose one —\n• Create a 1/1 white Kor Ally creature token.\n• Creatures you control get +1/+1 until end of turn."),
    )
}
