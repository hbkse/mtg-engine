use crate::ids::ROTTENMOUTH_VIPER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Rottenmouth Viper: As an additional cost to cast this spell, you may sacrifice any number of nonland permanents. This spell costs {1} less to cast for each permanent sacrificed this way.
// Whenever this creature enters or attacks, put a blight counter on it. Then for each blight counter on it, each opponent loses 4 life unless that player sacrifices a nonland permanent of their choice or discards a card.
pub fn card() -> CardDefinition {
    let blight = || CounterKind::Named("blight".into());
    let nonland = || ObjectFilter::permanent().not_type(CardType::Land);
    CardDefinition::creature(
        ROTTENMOUTH_VIPER,
        "Rottenmouth Viper",
        "{5}{B}",
        &["Elemental", "Snake"],
        6,
        6,
    )
    // Rules 601.2b / 601.2f: the sacrifices announced reduce the total cost.
    .with_ability(Ability::AdditionalCost(Cost::sacrifice_any_number(nonland().you_control(), 0)))
    .with_ability(Ability::CostsLessBy(Amount::Aggregate {
        over: Objects::PaidForCost,
        what: Aggregate::Count,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::This,
                    counter: blight(),
                    count: Amount::Fixed(1),
                },
                Effect::Repeat {
                    times: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(blight()),
                    },
                    effect: Box::new(Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::PayOrElse {
                            payer: PlayerRef::ThatPlayer,
                            cost: ResolutionCost::SacrificeOrDiscard {
                                sacrifice: nonland(),
                                discard: ObjectFilter::card_in_hand(),
                            },
                            then: None,
                            otherwise: Some(Box::new(Effect::LoseLife {
                                player: PlayerRef::ThatPlayer,
                                amount: Amount::Fixed(4),
                            })),
                        }),
                    }),
                },
            ]),
        )
        .with_text("Whenever this creature enters or attacks, put a blight counter on it. Then for each blight counter on it, each opponent loses 4 life unless that player sacrifices a nonland permanent of their choice or discards a card."),
    )
}
