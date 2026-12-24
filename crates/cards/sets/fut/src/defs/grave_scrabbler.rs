use crate::ids::GRAVE_SCRABBLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grave Scrabbler: Madness {1}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
// When this creature enters, if its madness cost was paid, you may return target creature card from a graveyard to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVE_SCRABBLER,
        "Grave Scrabbler",
        "{3}{B}",
        &["Zombie"],
        2,
        2,
    )
    .with_ability(Ability::madness("{1}{B}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::AlternativeCostPaid(AlternativeCost::Madness),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, if its madness cost was paid, you may return target creature card from a graveyard to its owner's hand."),
    )
}
