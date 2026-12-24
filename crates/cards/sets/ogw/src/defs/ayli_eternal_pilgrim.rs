use crate::helpers::*;
use crate::ids::AYLI_ETERNAL_PILGRIM;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Ayli, Eternal Pilgrim: Deathtouch. {1}, Sacrifice another creature: You gain life equal to the sacrificed creature's toughness. {1}{W}{B}, Sacrifice another creature: Exile target nonland permanent. Activate only if you have at least 10 life more than your starting life total.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AYLI_ETERNAL_PILGRIM,
        "Ayli, Eternal Pilgrim",
        "{W}{B}",
        &["Kor", "Cleric"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::activated(
        vec![
            mana("{1}"),
            Cost::SacrificeMatching(creatures_you_control().other()),
        ],
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Quantity {
                of: Objects::PaidForCost,
                what: Quantity::Toughness,
            },
        },
    ).with_text("{1}, Sacrifice another creature: You gain life equal to the sacrificed creature's toughness."))
    .with_ability(activated(
        vec![
            mana("{1}{W}{B}"),
            Cost::SacrificeMatching(creatures_you_control().other()),
        ],
        vec![TargetSpec::object(nonland_permanent())],
        Effect::exile(Objects::Target(0)),
        false,
        false,
        Some(Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(Amount::LifeOf(PlayerRef::Controller)),
                Box::new(Amount::StartingLife),
            ),
            n: 10,
        }),
    ).with_text("{1}{W}{B}, Sacrifice another creature: Exile target nonland permanent. Activate only if you have at least 10 life more than your starting life total."))
}
