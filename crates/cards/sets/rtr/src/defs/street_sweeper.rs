use crate::ids::STREET_SWEEPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Street Sweeper: Whenever this creature attacks, destroy all Auras attached to target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STREET_SWEEPER,
        "Street Sweeper",
        "{6}",
        &["Construct"],
        4,
        6,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .attached_to(ObjectFilter::permanent().with(Predicate::IsTarget(0))),
            )),
        )
        .with_text("Whenever this creature attacks, destroy all Auras attached to target land."),
    )
}
