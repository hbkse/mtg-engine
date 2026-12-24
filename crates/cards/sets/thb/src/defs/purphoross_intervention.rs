use crate::helpers::*;
use crate::ids::PURPHOROSS_INTERVENTION;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Purphoros's Intervention: Choose one —
// • Create an X/1 red Elemental creature token with trample and haste. Sacrifice it at the beginning of the next end step.
// • Purphoros's Intervention deals twice X damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        PURPHOROSS_INTERVENTION,
        "Purphoros's Intervention",
        "{X}{R}",
    )
    .modal(vec![
        (
            vec![],
            Effect::seq(vec![
                Effect::sized_tokens_pt(
                    token("thb", token_ids::ELEMENTAL_X_1_RED),
                    Amount::Fixed(1),
                    Amount::X,
                    Amount::Fixed(1),
                )
                .named("created"),
                at_next_end_step(Effect::sacrifice(Objects::named("created"))),
            ]),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_type(CardType::Planeswalker),
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Scaled(Box::new(Amount::X), 2),
            },
        ),
    ])
}
