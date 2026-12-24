use crate::ids::CHILL_OF_FOREBODING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Chill of Foreboding: Each player mills five cards.
// Flashback {7}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHILL_OF_FOREBODING, "Chill of Foreboding", "{2}{U}")
        .with_ability(Ability::flashback("{7}{U}"))
        .spell(
            vec![],
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(5),
            },
        )
}
