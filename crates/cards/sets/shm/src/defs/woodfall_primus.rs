use crate::ids::WOODFALL_PRIMUS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Woodfall Primus: Trample
// When this creature enters, destroy target noncreature permanent.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODFALL_PRIMUS,
        "Woodfall Primus",
        "{5}{G}{G}{G}",
        &["Treefolk", "Shaman"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().not_type(CardType::Creature),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target noncreature permanent."),
    )
    .with_ability(Ability::persist())
}
