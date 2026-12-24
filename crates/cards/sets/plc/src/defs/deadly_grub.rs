use crate::helpers::*;
use crate::ids::DEADLY_GRUB;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Deadly Grub: Vanishing 3 (This creature enters with three time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// When this creature dies, if it had no time counters on it, create a 6/1 green Insect creature token with shroud. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEADLY_GRUB, "Deadly Grub", "{2}{B}", &["Insect"], 3, 1)
        .vanishing(Some(3))
        .with_ability(
            // Whether it had a time counter is judged as it last existed
            // (rule 603.10a).
            Ability::triggered_if(
                Trigger::this_dies(),
                Condition::Not(Box::new(Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .with_counter(CounterKind::time()),
                })),
                vec![],
                Effect::create_tokens(token("plc", token_ids::INSECT_6_1_GREEN), 1),
            )
            .with_text("When this creature dies, if it had no time counters on it, create a 6/1 green Insect creature token with shroud."),
        )
}
