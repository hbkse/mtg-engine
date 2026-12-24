use crate::ids::THE_WANDERER;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Wanderer: Prevent all noncombat damage that would be dealt to you and other permanents you control.
// −2: Exile target creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(THE_WANDERER, "The Wanderer", "{3}{W}", "", 5)
        .legendary()
        .with_subtypes(&[])
        .with_ability(Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: Some(false),
            to: Some(ObjectFilter::permanent().you_control().other()),
            from: None,
            to_player: Some(Who::You),
            amount: Default::default(),
        }))
        .with_ability(
            Ability::loyalty(
                -2,
                vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("−2: Exile target creature with power 4 or greater."),
        )
}
