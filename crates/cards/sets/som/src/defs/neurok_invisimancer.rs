use crate::ids::NEUROK_INVISIMANCER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Neurok Invisimancer: This creature can't be blocked.
// When this creature enters, target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEUROK_INVISIMANCER,
        "Neurok Invisimancer",
        "{1}{U}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("When this creature enters, target creature can't be blocked this turn."),
    )
}
