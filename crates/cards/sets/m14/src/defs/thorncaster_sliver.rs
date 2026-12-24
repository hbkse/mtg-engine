use crate::ids::THORNCASTER_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thorncaster Sliver: Sliver creatures you control have "Whenever this creature attacks, it deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORNCASTER_SLIVER,
        "Thorncaster Sliver",
        "{4}{R}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().subtype("Sliver").you_control(),
        ability: Box::new(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached_self()),
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("Whenever this creature attacks, it deals 1 damage to any target."),
        ),
    }))
}
