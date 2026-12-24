use crate::ids::GHOULCALLERS_BELL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ghoulcaller's Bell: {T}: Each player mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GHOULCALLERS_BELL, "Ghoulcaller's Bell", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::Mill {
                    player: PlayerRef::ThatPlayer,
                    count: Amount::Fixed(1),
                }),
            },
        )
        .with_text("{T}: Each player mills a card."),
    )
}
