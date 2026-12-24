use crate::ids::FINALE_OF_PROMISE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Finale of Promise: You may cast up to one target instant card and/or up to one target sorcery card from your graveyard each with mana value X or less without paying their mana costs. If a spell cast this way would be put into your graveyard, exile it instead. If X is 10 or more, copy each of those spells twice. You may choose new targets for the copies.
pub fn card() -> CardDefinition {
    let card = |t: CardType| {
        TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(t)
                .max_mana_value_amount(Amount::X),
        )
        .optional()
    };
    CardDefinition::sorcery(FINALE_OF_PROMISE, "Finale of Promise", "{X}{R}{R}").spell(
        vec![card(CardType::Instant), card(CardType::Sorcery)],
        Effect::seq(vec![
            // Rule 608.2g: cast while this resolves, in the order chosen.
            Effect::cast_any_number(Objects::EachTarget, true).exiled_instead_of_graveyard(),
            // Rule 707.10: each spell cast this way, twice.
            Effect::If {
                condition: Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 10,
                },
                then: Box::new(Effect::copy_spells(Objects::CastThisWay).times(2)),
                otherwise: None,
            },
        ]),
    )
}
