use crate::helpers::*;
use crate::ids::THE_DARKHOLD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::ObjectFilter;

// The Darkhold: {T}: Put a sin counter on The Darkhold. Draw a card for each sin counter on it, then you lose 1 life for each card in your hand.
// {6}{B}{B}, {T}: Each player's life total becomes the lowest life total among all players. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    // The lowest of every life total: yours, and the least among opponents
    // (the greatest negated life, negated).
    let lowest = Amount::Min(vec![
        Amount::LifeOf(PlayerRef::Controller),
        Amount::Scaled(
            Box::new(Amount::GreatestForPlayers {
                players: PlayerRef::EachOpponent,
                amount: Box::new(Amount::Scaled(
                    Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                    -1,
                )),
            }),
            -1,
        ),
    ]);
    CardDefinition::artifact(THE_DARKHOLD, "The Darkhold", "{1}{B}{B}")
        .legendary()
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("sin"), 1),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("sin")),
                        },
                    },
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: count(ObjectFilter::card_in_hand().you_control()),
                    },
                ]),
            )
            .with_text("{T}: Put a sin counter on The Darkhold. Draw a card for each sin counter on it, then you lose 1 life for each card in your hand."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{6}{B}{B}"), Cost::Tap],
                vec![],
                Effect::SetLifeTotal {
                    player: PlayerRef::EachPlayer,
                    amount: lowest,
                },
            )
            .with_text("{6}{B}{B}, {T}: Each player's life total becomes the lowest life total among all players. Activate only as a sorcery."),
        )
}
