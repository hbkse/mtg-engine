use crate::helpers::ice_age::only_if;
use crate::helpers::*;
use crate::ids::STEADFAST_UNICORN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Steadfast Unicorn: {3}{W}: Creatures you control get +1/+1 and gain vigilance until end of turn. Activate only during your turn. (Attacking doesn't cause them to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEADFAST_UNICORN,
        "Steadfast Unicorn",
        "{W}",
        &["Unicorn"],
        1,
        2,
    )
    .with_ability(
        only_if(
            Ability::activated(
                vec![mana("{3}{W}")],
                vec![],
                Effect::seq(vec![
                    pump_team(1, 1),
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Vigilance,
                    ),
                ]),
            ),
            Condition::YourTurn,
        )
        .with_text("{3}{W}: Creatures you control get +1/+1 and gain vigilance until end of turn. Activate only during your turn. (Attacking doesn't cause them to tap.)"),
    )
}
