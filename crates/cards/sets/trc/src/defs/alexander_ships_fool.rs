use crate::ids::ALEXANDER_SHIPS_FOOL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};

// Alexander, Ship's Fool: Vigilance, haste
// {T}: Each player reveals the top card of their library, then draws a card. Alexander deals X damage to a random opponent, where X is the greatest mana value among cards revealed this way.
pub fn card() -> CardDefinition {
    let tops = || Objects::TopOfLibrary {
        of: PlayerRef::EachPlayer,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        ALEXANDER_SHIPS_FOOL,
        "Alexander, Ship's Fool",
        "{3}{R}{W}",
        &["Klingon", "Human"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::Reveal(tops()),
                // Rule 608.2h: the cards as they were revealed, before they're drawn.
                Effect::SetX(Amount::Aggregate {
                    over: tops(),
                    what: Aggregate::GreatestManaValue,
                }),
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(1),
                },
                // Two players: a random opponent is the opponent.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::X,
                },
            ]),
        )
        .with_text("{T}: Each player reveals the top card of their library, then draws a card. Alexander deals X damage to a random opponent, where X is the greatest mana value among cards revealed this way."),
    )
}
