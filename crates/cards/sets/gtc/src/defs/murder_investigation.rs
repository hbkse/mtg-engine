use crate::helpers::*;
use crate::ids::MURDER_INVESTIGATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Murder Investigation: Enchant creature you control
// When enchanted creature dies, create X 1/1 white Soldier creature tokens, where X is its power.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MURDER_INVESTIGATION,
        "Murder Investigation",
        "{1}{W}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.10a: its power is as it last existed on the
            // battlefield (608.2h).
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("ori", token_ids::SOLDIER_1_1_WHITE)),
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("When enchanted creature dies, create X 1/1 white Soldier creature tokens, where X is its power."),
    )
}
