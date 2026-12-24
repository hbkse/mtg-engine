use crate::helpers::*;
use crate::ids::HONEST_RUTSTEIN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Honest Rutstein: When Honest Rutstein enters, return target creature card from your graveyard to your hand.
// Creature spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HONEST_RUTSTEIN,
        "Honest Rutstein",
        "{1}{B}{G}",
        &["Human", "Warlock"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When Honest Rutstein enters, return target creature card from your graveyard to your hand."),
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
        amount: 1,
        per: None,
    }))
}
