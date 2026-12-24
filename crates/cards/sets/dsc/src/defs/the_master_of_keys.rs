use crate::helpers::*;
use crate::ids::THE_MASTER_OF_KEYS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// The Master of Keys: Flying
// When The Master of Keys enters, put X +1/+1 counters on it and mill twice X cards.
// Each enchantment card in your graveyard has escape. The escape cost is equal to the card's mana cost plus exile three other cards from your graveyard. (You may cast cards from your graveyard for their escape cost.)
pub fn card() -> CardDefinition {
    // Rule 107.3m: the X chosen as it was cast.
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::ValueOfX,
    };
    CardDefinition::creature(
        THE_MASTER_OF_KEYS,
        "The Master of Keys",
        "{X}{W}{U}{B}",
        &["Horror"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::Matching(ObjectFilter::attached_self()),
                counter: CounterKind::PlusOnePlusOne,
                count: x(),
            },
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Scaled(Box::new(x()), 2),
            },
        ]))
        .with_text(
            "When The Master of Keys enters, put X +1/+1 counters on it and mill twice X cards.",
        ),
    )
    // Rules 702.138a / 613.1f: a granted escape.
    .with_ability(have(
        ObjectFilter::card_in_graveyard()
            .you_own()
            .with_type(CardType::Enchantment),
        Ability::escape_equal_to_mana_cost(3),
    ))
}
