use crate::helpers::*;
use crate::ids::PHYREXIAN_DREADNOUGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Phyrexian Dreadnought: Trample
// When this creature enters, sacrifice it unless you sacrifice any number of creatures with total power 12 or greater.
pub fn card() -> CardDefinition {
    let mut chosen = Effect::choose_any_number(PlayerRef::Controller, creatures_you_control());
    if let Effect::ChooseObjects { together, .. } = &mut chosen {
        together.push(Together::TotalPowerAtLeast(Amount::Fixed(12)));
    }
    let chosen = chosen.named("chosen");
    CardDefinition::creature(
        PHYREXIAN_DREADNOUGHT,
        "Phyrexian Dreadnought",
        "{1}",
        &["Phyrexian", "Dreadnought"],
        12,
        12,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Perform {
                effect: Box::new(Effect::seq(vec![
                    chosen,
                    Effect::sacrifice(Objects::named("chosen")),
                ])),
                // Without the creatures of negative power, the most there is.
                payable: Some(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control().min_power(1)),
                        what: Aggregate::TotalPower,
                    },
                    n: 12,
                }),
            },
            then: None,
            otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                ObjectFilter::attached_self(),
            )))),
        })
        .with_text("When this creature enters, sacrifice it unless you sacrifice any number of creatures with total power 12 or greater."),
    )
}
