use crate::helpers::*;
use crate::ids::PREHISTORIC_PET;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Prehistoric Pet: This creature can't be blocked by creatures with greater power.
// {1}{W}, {T}: Return another target creature you control to its owner's hand. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PREHISTORIC_PET,
        "Prehistoric Pet",
        "{W}",
        &["Dinosaur", "Ninja"],
        1,
        2,
    )
    // Rule 608.2h: "greater power" is this creature's power as it's
    // checked.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power_amount(
            Amount::Plus(
                Box::new(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
                1,
            ),
        )),
    }))
    .with_ability(
        activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::creature().you_control().other()],
            Effect::ReturnToHand(Objects::Target(0)),
            false,
            false,
            Some(Condition::YourTurn),
        )
        .with_text("{1}{W}, {T}: Return another target creature you control to its owner's hand. Activate only during your turn."),
    )
}
