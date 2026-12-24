use crate::helpers::*;
use crate::ids::RHOVANION_RAMPAGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::object::CounterKind;

// Rhovanion Rampager: Whenever this creature attacks, you may sacrifice another creature. If you do, put a number of +1/+1 counters on this creature equal to the sacrificed creature's power.
// When this creature dies, amass Goblins X, where X is this creature's power. (Put X +1/+1 counters on an Army you control. It's also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHOVANION_RAMPAGER,
        "Rhovanion Rampager",
        "{2}{B}",
        &["Wolf"],
        3,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creatures_you_control().other(),
            },
            // The sacrificed creature's power as it last existed (608.2h).
            then: Some(Box::new(Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::named("paid"),
                    what: Quantity::Power,
                },
            })),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may sacrifice another creature. If you do, put a number of +1/+1 counters on this creature equal to the sacrificed creature's power."),
    )
    // Its power as it last existed on the battlefield (rule 608.2h).
    .with_ability(
        Ability::when_dies(Effect::amass(
            PlayerRef::Controller,
            "Goblin",
            Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        ))
        .with_text("When this creature dies, amass Goblins X, where X is this creature's power."),
    )
}
