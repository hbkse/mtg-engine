use crate::helpers::*;
use crate::ids::UGLUK_OF_THE_WHITE_HAND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Uglúk of the White Hand: Whenever another creature you control dies, put a +1/+1 counter on Uglúk. If that creature was a Goblin or Orc, put two +1/+1 counters on Uglúk instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UGLUK_OF_THE_WHITE_HAND,
        "Uglúk of the White Hand",
        "{2}{B}{R}",
        &["Orc", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .subtype("Goblin")
                        .subtype("Orc"),
                },
                Effect::plus_one_counters_on_self(2),
                plus_one_counter(Objects::This),
            ),
        )
        .with_text("Whenever another creature you control dies, put a +1/+1 counter on Uglúk. If that creature was a Goblin or Orc, put two +1/+1 counters on Uglúk instead."),
    )
}
