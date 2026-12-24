use crate::helpers::*;
use crate::ids::VAULTGUARD_TROOPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Vaultguard Trooper: At the beginning of your end step, if you control two or more tapped creatures, you may discard your hand. If you do, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAULTGUARD_TROOPER,
        "Vaultguard Trooper",
        "{4}{R}",
        &["Kavu", "Soldier"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            control_at_least(ObjectFilter::creature().you_control().tapped(true), 2),
            vec![],
            // A hand can be discarded even when it's empty (rule 701.9b).
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                    Effect::draw(2),
                ])),
            },
        )
        .with_text("At the beginning of your end step, if you control two or more tapped creatures, you may discard your hand. If you do, draw two cards."),
    )
}
