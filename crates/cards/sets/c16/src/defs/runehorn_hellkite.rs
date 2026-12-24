use crate::helpers::*;
use crate::ids::RUNEHORN_HELLKITE;
use mtg_engine_core::ability::{Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Runehorn Hellkite: Flying
// {5}{R}, Exile this card from your graveyard: Each player discards their hand, then draws seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUNEHORN_HELLKITE,
        "Runehorn Hellkite",
        "{5}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        from_graveyard(
            vec![mana("{5}{R}"), Cost::ExileThis],
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachPlayer,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(7),
                },
            ]),
            false,
        )
        .with_text(
            "{5}{R}, Exile this card from your graveyard: Each player discards their hand, then draws seven cards.",
        ),
    )
}
