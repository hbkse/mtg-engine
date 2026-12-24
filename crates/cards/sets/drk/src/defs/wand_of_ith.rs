use crate::helpers::*;
use crate::ids::WAND_OF_ITH;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Wand of Ith: {3}, {T}: Target player reveals a card at random from their hand. If it's a land card, that player discards it unless they pay 1 life. If it isn't a land card, the player discards it unless they pay life equal to its mana value. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WAND_OF_ITH, "Wand of Ith", "{4}").with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(
                            ObjectFilter::card_in_hand().controlled_by_target(0),
                        ),
                        filter: ObjectFilter::card_in_hand(),
                        count: 1,
                    }
                    .named("chosen"),
                    Effect::Reveal(Objects::named("chosen")).named("revealed"),
                    Effect::PayOrElse {
                        payer: PlayerRef::Target(0),
                        cost: ResolutionCost::Life {
                            amount: Amount::IfElse {
                                condition: Box::new(Condition::Matches {
                                    what: Objects::named("revealed"),
                                    filter: ObjectFilter::in_zone(FilterZone::Any)
                                        .with_type(CardType::Land),
                                }),
                                then: Box::new(Amount::Fixed(1)),
                                otherwise: Box::new(Amount::Quantity {
                                    of: Objects::named("revealed"),
                                    what: Quantity::ManaValue,
                                }),
                            },
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::DiscardObjects(Objects::named(
                            "revealed",
                        )))),
                    },
                ]),
            )
        })
        .with_text("{3}, {T}: Target player reveals a card at random from their hand. If it's a land card, that player discards it unless they pay 1 life. If it isn't a land card, the player discards it unless they pay life equal to its mana value. Activate only during your turn."),
    )
}
