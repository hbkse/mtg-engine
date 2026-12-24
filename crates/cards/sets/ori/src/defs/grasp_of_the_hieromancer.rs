use crate::ids::GRASP_OF_THE_HIEROMANCER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Grasp of the Hieromancer: Enchant creature
// Enchanted creature gets +1/+1 and has "Whenever this creature attacks, tap target creature defending player controls."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GRASP_OF_THE_HIEROMANCER,
        "Grasp of the Hieromancer",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                )],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text(
                "Whenever this creature attacks, tap target creature defending player controls.",
            ),
        ),
    }))
}
