use crate::helpers::*;
use crate::ids::SPINED_SLIVER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Spined Sliver: Whenever a Sliver becomes blocked, that Sliver gets +1/+1 until end of turn for each creature blocking it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPINED_SLIVER, "Spined Sliver", "{R}{G}", &["Sliver"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::permanent().subtype("Sliver"),
                    each_creature: false,
                    by: None,
                },
                vec![],
                {
                    let blockers = || {
                        count(ObjectFilter::creature().blocking(
                            ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
                        ))
                    };
                    Effect::Pump {
                        what: Objects::Triggering,
                        power: blockers(),
                        toughness: blockers(),
                    }
                },
            )
            .with_text("Whenever a Sliver becomes blocked, that Sliver gets +1/+1 until end of turn for each creature blocking it."),
        )
}
