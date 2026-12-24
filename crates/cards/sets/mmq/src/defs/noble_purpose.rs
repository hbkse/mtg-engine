use crate::helpers::*;
use crate::ids::NOBLE_PURPOSE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};

// Noble Purpose: Whenever a creature you control deals combat damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NOBLE_PURPOSE, "Noble Purpose", "{3}{W}{W}").with_ability(
        Ability::triggered(
            // Rules 510.2, 603.2c: once for each creature, on all the
            // combat damage it dealt in the step.
            Trigger::On(
                EventFilter::new(EventKind::SourceDealtDamage)
                    .source(creatures_you_control())
                    .with(EventPredicate::Combat(true)),
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever a creature you control deals combat damage, you gain that much life."),
    )
}
