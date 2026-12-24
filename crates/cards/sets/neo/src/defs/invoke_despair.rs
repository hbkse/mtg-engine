use crate::helpers::*;
use crate::ids::INVOKE_DESPAIR;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invoke Despair: Target opponent sacrifices a creature of their choice. If they can't, they lose 2 life and you draw a card. Then repeat this process for an enchantment and a planeswalker.
pub fn card() -> CardDefinition {
    let step = |filter: ObjectFilter| {
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter,
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::named("sacrificed"),
                    n: 0,
                },
                Effect::seq(vec![lose(2, PlayerRef::Target(0)), Effect::draw(1)]),
            ),
        ])
    };
    CardDefinition::sorcery(INVOKE_DESPAIR, "Invoke Despair", "{1}{B}{B}{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            step(ObjectFilter::creature()),
            step(ObjectFilter::permanent().with_type(CardType::Enchantment)),
            step(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
        ]),
    )
}
