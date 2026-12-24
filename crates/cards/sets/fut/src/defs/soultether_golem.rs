use crate::helpers::*;
use crate::ids::SOULTETHER_GOLEM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Soultether Golem: Vanishing 1 (This creature enters with a time counter on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// Whenever another creature you control enters, put a time counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULTETHER_GOLEM,
        "Soultether Golem",
        "{2}",
        &["Golem"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .vanishing(Some(1))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control().other()),
            vec![],
            put_counters(Objects::This, CounterKind::time(), 1),
        )
        .with_text(
            "Whenever another creature you control enters, put a time counter on this creature.",
        ),
    )
}
