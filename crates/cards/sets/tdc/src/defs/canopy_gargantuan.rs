use crate::helpers::*;
use crate::ids::CANOPY_GARGANTUAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;

// Canopy Gargantuan: Flying, ward {2}
// At the beginning of your upkeep, put a number of +1/+1 counters on each other creature you control equal to that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CANOPY_GARGANTUAN, "Canopy Gargantuan", "{5}{G}{G}", &["Dragon"], 7, 7)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            // Rule 608.2h: each creature's own toughness, all determined
            // before any counter is put.
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(creatures_you_control().other()),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Quantity {
                        of: Objects::Affected,
                        what: Quantity::Toughness,
                    },
                },
            )
            .with_text("At the beginning of your upkeep, put a number of +1/+1 counters on each other creature you control equal to that creature's toughness."),
        )
}
