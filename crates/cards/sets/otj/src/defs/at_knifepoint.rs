use crate::helpers::*;
use crate::ids::AT_KNIFEPOINT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};

// At Knifepoint: During your turn, outlaws you control have first strike. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
// Whenever you commit a crime, create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery." This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AT_KNIFEPOINT, "At Knifepoint", "{1}{B}{R}")
        .with_ability(self_static(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: outlaws_you_control(),
                ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
            },
        ))
        // Rule 700.13.
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::commits_crime(Who::You),
                vec![],
                create_mercenary(Amount::Fixed(1)),
            )
            .with_text("Whenever you commit a crime, create a 1/1 red Mercenary creature token with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\" This ability triggers only once each turn."),
        )
}
