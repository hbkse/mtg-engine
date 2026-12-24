use crate::helpers::*;
use crate::ids::BLACK_PANTHER_VANGUARD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Black Panther, Vanguard: Whenever another nontoken Hero you control enters, choose one —
// • Create a 1/1 white Soldier creature token.
// • Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_PANTHER_VANGUARD,
        "Black Panther, Vanguard",
        "{2}{G}{W}",
        &["Human", "Warrior", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Hero")
                    .you_control()
                    .token(false)
                    .other(),
            ),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("msh", token_ids::SOLDIER_1_1_WHITE), 1),
                ),
                (vec![], pump_team(1, 1)),
            ],
            false,
        )
        .with_text("Whenever another nontoken Hero you control enters, choose one —\n• Create a 1/1 white Soldier creature token.\n• Creatures you control get +1/+1 until end of turn."),
    )
}
