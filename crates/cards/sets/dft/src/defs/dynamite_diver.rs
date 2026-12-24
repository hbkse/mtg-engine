use crate::ids::DYNAMITE_DIVER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dynamite Diver: This creature saddles Mounts and crews Vehicles as though its power were 2 greater.
// When this creature dies, it deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DYNAMITE_DIVER,
        "Dynamite Diver",
        "{R}",
        &["Goblin", "Pilot"],
        1,
        1,
    )
    .with_ability(Ability::Static(
        StaticAbility::crews_and_saddles_as_though_power_greater(ObjectFilter::attached_self(), 2),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("When this creature dies, it deals 1 damage to any target."),
    )
}
