use crate::helpers::*;
use crate::ids::THE_WATER_CRYSTAL;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// The Water Crystal: Blue spells you cast cost {1} less to cast.
// If an opponent would mill one or more cards, they mill that many cards plus four instead.
// {4}{U}{U}, {T}: Each opponent mills cards equal to the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_WATER_CRYSTAL, "The Water Crystal", "{2}{U}{U}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().color(Color::Blue),
            amount: 1,
            per: None,
        }))
        // Rules 614.1a, 701.17a.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Mill { who: Who::Opponent },
            instead: Instead::Plus(Amount::Fixed(4)),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{U}{U}"), Cost::Tap],
                vec![],
                Effect::Mill {
                    player: PlayerRef::EachOpponent,
                    count: count(ObjectFilter::card_in_hand().you_control()),
                },
            )
            .with_text("{4}{U}{U}, {T}: Each opponent mills cards equal to the number of cards in your hand."),
        )
}
