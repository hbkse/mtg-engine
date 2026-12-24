use crate::ids::AVEN_COURIER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aven Courier: Flying
// Whenever this creature attacks, choose a counter on a permanent you control. Put a counter of that kind on target permanent you control if it doesn't have a counter of that kind on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_COURIER,
        "Aven Courier",
        "{1}{U}",
        &["Bird", "Advisor"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::permanent().you_control()],
            // The kind is chosen as this resolves (608.2d).
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent().you_control().with_any_counter(),
                    1,
                )
                .named("bearing it"),
                Effect::CounterOfChosenKind {
                    on: Objects::named("bearing it"),
                    onto: Objects::Target(0),
                    only_if_lacking: true,
                },
            ]),
        )
        .with_text("Whenever this creature attacks, choose a counter on a permanent you control. Put a counter of that kind on target permanent you control if it doesn't have a counter of that kind on it."),
    )
}
