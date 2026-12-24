use crate::ids::RUIN_GRINDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Ruin Grinder: Menace
// When this creature dies, each player may discard their hand and draw seven cards.
// Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUIN_GRINDER, "Ruin Grinder", "{5}{R}", &["Construct"], 7, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            // Rules 101.4 / 608.2e: each player decides in turn order, then
            // those who do discard at once, then they draw.
            Ability::when_dies(Effect::EachPlayerMay {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::EachWhoDoes,
                        count: None,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::EachWhoDoes,
                        count: Amount::Fixed(7),
                    },
                ])),
            })
            .with_text(
                "When this creature dies, each player may discard their hand and draw seven cards.",
            ),
        )
        .with_ability(Ability::typecycling("Mountain", "{2}"))
}
