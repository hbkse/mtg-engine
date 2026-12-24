use crate::helpers::*;
use crate::ids::SORIN_GRIM_NEMESIS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sorin, Grim Nemesis: +1: Reveal the top card of your library and put that card into your hand. Each opponent loses life equal to its mana value.
// −X: Sorin deals X damage to target creature or planeswalker and you gain X life.
// −9: Create a number of 1/1 black Vampire Knight creature tokens with lifelink equal to the highest life total among all players.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::planeswalker(
        SORIN_GRIM_NEMESIS,
        "Sorin, Grim Nemesis",
        "{4}{W}{B}",
        "Sorin",
        6,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Quantity {
                        of: top(),
                        what: Quantity::ManaValue,
                    },
                },
                Effect::ReturnToHand(top()),
            ]),
        )
        .with_text("+1: Reveal the top card of your library and put that card into your hand. Each opponent loses life equal to its mana value."),
    )
    .with_ability(
        Ability::loyalty_minus_x(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            ]),
        )
        .with_text("−X: Sorin deals X damage to target creature or planeswalker and you gain X life."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("soi", token_ids::VAMPIRE_KNIGHT),
                Amount::GreatestForPlayers {
                    players: PlayerRef::EachPlayer,
                    amount: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                },
            ),
        )
        .with_text("−9: Create a number of 1/1 black Vampire Knight creature tokens with lifelink equal to the highest life total among all players."),
    )
}
