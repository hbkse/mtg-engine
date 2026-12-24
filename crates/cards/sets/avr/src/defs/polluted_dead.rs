use crate::ids::POLLUTED_DEAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Polluted Dead: When this creature dies, destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(POLLUTED_DEAD, "Polluted Dead", "{4}{B}", &["Zombie"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature dies, destroy target land."),
        )
}
