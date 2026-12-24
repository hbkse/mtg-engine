use crate::helpers::*;
use crate::ids::QUAKEFOOT_CYCLOPS;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Quakefoot Cyclops: When this creature enters, up to two target creatures can't block this turn.
// Cycling {1}{R} ({1}{R}, Discard this card: Draw a card.)
// When you cycle this card, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUAKEFOOT_CYCLOPS,
        "Quakefoot Cyclops",
        "{4}{R}",
        &["Cyclops"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
        )
        .with_text("When this creature enters, up to two target creatures can't block this turn."),
    )
    .with_ability(Ability::cycling("{1}{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("When you cycle this card, target creature can't block this turn."),
    )
}
