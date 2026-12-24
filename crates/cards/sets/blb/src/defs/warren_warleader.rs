use crate::helpers::*;
use crate::ids::WARREN_WARLEADER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Warren Warleader: Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// Whenever you attack, choose one —
// • Create a 1/1 white Rabbit creature token that's tapped and attacking.
// • Attacking creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARREN_WARLEADER,
        "Warren Warleader",
        "{2}{W}{W}",
        &["Rabbit", "Knight"],
        4,
        4,
    )
    .offspring("{2}")
    .with_ability(
        Ability::triggered_modal(
            Trigger::attack(Who::You, 1),
            None,
            vec![
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::CreateTokens {
                            player: PlayerRef::Controller,
                            token: Box::new(token("blb", token_ids::RABBIT)),
                            count: Amount::Fixed(1),
                            tapped: true,
                            counters: vec![],
                            attached_to: None,
                        }.named("created"),
                        // Rule 508.4: attacking, but it never attacked.
                        Effect::PutIntoCombatAttacking(Objects::named("created")),
                    ]),
                ),
                (
                    vec![],
                    Effect::Pump {
                        what: Objects::Matching(creatures_you_control().attacking()),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(1),
                    },
                ),
            ],
            false,
        )
        .with_text("Whenever you attack, choose one —\n• Create a 1/1 white Rabbit creature token that's tapped and attacking.\n• Attacking creatures you control get +1/+1 until end of turn."),
    )
}
