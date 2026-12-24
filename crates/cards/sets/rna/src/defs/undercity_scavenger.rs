use crate::helpers::*;
use crate::ids::UNDERCITY_SCAVENGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Undercity Scavenger: When this creature enters, you may sacrifice another creature. If you do, put two +1/+1 counters on this creature, then scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UNDERCITY_SCAVENGER, "Undercity Scavenger", "{3}{B}", &["Ogre", "Warrior"], 3, 3)
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: creatures_you_control().other(),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::plus_one_counters_on_self(2),
                    Effect::scry(2),
                ]))),
                otherwise: None,
            })
            .with_text("When this creature enters, you may sacrifice another creature. If you do, put two +1/+1 counters on this creature, then scry 2."),
        )
}
