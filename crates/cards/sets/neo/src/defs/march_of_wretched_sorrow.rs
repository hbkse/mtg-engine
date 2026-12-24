use crate::helpers::*;
use crate::ids::MARCH_OF_WRETCHED_SORROW;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// March of Wretched Sorrow: As an additional cost to cast this spell, you may exile any number of black cards from your hand. This spell costs {2} less to cast for each card exiled this way.
// March of Wretched Sorrow deals X damage to target creature or planeswalker and you gain X life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        MARCH_OF_WRETCHED_SORROW,
        "March of Wretched Sorrow",
        "{X}{B}",
    )
    // Rules 601.2b / 601.2f: the cards exiled reduce the total cost.
    .with_ability(Ability::AdditionalCost(Cost::ExileAnyNumber {
        filter: ObjectFilter::card_in_hand().you_own().color(Color::Black),
        together: vec![],
    }))
    .with_ability(Ability::CostsLessBy(Amount::Scaled(
        Box::new(Amount::Aggregate {
            over: Objects::PaidForCost,
            what: Aggregate::Count,
        }),
        2,
    )))
    .spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ]),
    )
}
