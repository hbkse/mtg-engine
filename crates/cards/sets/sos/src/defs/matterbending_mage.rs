use crate::ids::MATTERBENDING_MAGE;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Matterbending Mage: When this creature enters, return up to one other target creature to its owner's hand.
// Whenever you cast a spell with {X} in its mana cost, this creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MATTERBENDING_MAGE,
        "Matterbending Mage",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().other().optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return up to one other target creature to its owner's hand."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().x_in_mana_cost()),
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("Whenever you cast a spell with {X} in its mana cost, this creature can't be blocked this turn."),
    )
}
