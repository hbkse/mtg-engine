use crate::ids::TEMPLE_BELL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Temple Bell: {T}: Each player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TEMPLE_BELL, "Temple Bell", "{3}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::DrawCards {
                    player: PlayerRef::ThatPlayer,
                    count: Amount::Fixed(1),
                }),
            },
        )
        .with_text("{T}: Each player draws a card."),
    )
}
