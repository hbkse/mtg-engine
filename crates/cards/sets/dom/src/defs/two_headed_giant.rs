use crate::ids::TWO_HEADED_GIANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Two-Headed Giant: Whenever this creature attacks, flip two coins. If both coins come up heads, this creature gains double strike until end of turn. If both coins come up tails, this creature gains menace until end of turn.
pub fn card() -> CardDefinition {
    let heads = |n: i32| Condition::AmountEquals {
        amount: Amount::named("wins"),
        n,
    };
    CardDefinition::creature(
        TWO_HEADED_GIANT,
        "Two-Headed Giant",
        "{2}{R}{R}",
        &["Giant", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::flip_coins(2).named("wins"),
            Effect::when(
                heads(2),
                Effect::gain_keyword(Objects::This, Keyword::DoubleStrike),
            ),
            Effect::when(
                heads(0),
                Effect::gain_keyword(Objects::This, Keyword::Menace),
            ),
        ]))
        .with_text("Whenever this creature attacks, flip two coins. If both coins come up heads, this creature gains double strike until end of turn. If both coins come up tails, this creature gains menace until end of turn."),
    )
}
