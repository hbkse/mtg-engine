use crate::helpers::*;
use crate::ids::BATTLE_OF_FROST_AND_FIRE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Battle of Frost and Fire: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — This Saga deals 4 damage to each non-Giant creature and each planeswalker.
// II — Scry 3.
// III — Whenever you cast a spell with mana value 5 or greater this turn, draw two cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::saga(BATTLE_OF_FROST_AND_FIRE, "Battle of Frost and Fire", "{3}{U}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::permanent().any_of(vec![
                        ObjectFilter::creature().not_subtype("Giant"),
                        ObjectFilter::permanent().with_type(CardType::Planeswalker),
                    ])),
                    amount: Amount::Fixed(4),
                },
            )
            .with_text("I — This Saga deals 4 damage to each non-Giant creature and each planeswalker."),
        )
        .with_ability(Ability::chapter(&[2], vec![], Effect::scry(3)).with_text("II — Scry 3."))
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::you_cast(
                        ObjectFilter::spell().min_mana_value(5),
                    ))),
                    Effect::seq(vec![Effect::draw(2), discard(1)]),
                ),
            )
            .with_text("III — Whenever you cast a spell with mana value 5 or greater this turn, draw two cards, then discard a card."),
        )
}
