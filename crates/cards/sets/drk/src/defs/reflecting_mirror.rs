use crate::helpers::*;
use crate::ids::REFLECTING_MIRROR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Reflecting Mirror: {X}, {T}: Change the target of target spell with a single target if that target is you. The new target must be a player. X is twice the mana value of that spell.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(REFLECTING_MIRROR, "Reflecting Mirror", "{4}").with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::spell()
                    .with_single_target()
                    .targets_only_player(ControllerFilter::You),
            )],
            Effect::change_target_to(0, TargetFilter::Player(ControllerFilter::Any)),
        )
        .with_x_is(Amount::Scaled(
            Box::new(Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::ManaValue,
            }),
            2,
        ))
        .with_text("{X}, {T}: Change the target of target spell with a single target if that target is you. The new target must be a player. X is twice the mana value of that spell."),
    )
}
