use crate::helpers::*;
use crate::ids::THOUGHTBOUND_PRIMOC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Thoughtbound Primoc: Flying
// At the beginning of your upkeep, if a player controls more Wizards than each other player, the player who controls the most Wizards gains control of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUGHTBOUND_PRIMOC,
        "Thoughtbound Primoc",
        "{2}{R}",
        &["Bird", "Beast"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            // Two players: one controls more unless they control equally many.
            Condition::Not(Box::new(Condition::AmountEquals {
                amount: lead(),
                n: 0,
            })),
            vec![],
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: lead(),
                    n: 1,
                },
                gains(PlayerRef::Controller),
                gains(PlayerRef::EachOpponent),
            ),
        )
        .with_text("At the beginning of your upkeep, if a player controls more Wizards than each other player, the player who controls the most Wizards gains control of this creature."),
    )
}

/// How many more Wizards you control than your opponent.
fn lead() -> Amount {
    Amount::Minus(
        Box::new(count(of_type("Wizard").you_control())),
        Box::new(count(of_type("Wizard").opponent_controls())),
    )
}

fn gains(player: PlayerRef) -> Effect {
    Effect::GainControl {
        what: Objects::This,
        player,
        until_end_of_turn: false,
    }
}
