use crate::ids::RAVENOUS_BABOONS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ravenous Baboons: When this creature enters, destroy target nonbasic land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_BABOONS,
        "Ravenous Baboons",
        "{3}{R}",
        &["Monkey"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target nonbasic land."),
    )
}
