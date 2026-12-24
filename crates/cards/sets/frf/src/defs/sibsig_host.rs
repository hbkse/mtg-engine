use crate::ids::SIBSIG_HOST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sibsig Host: When this creature enters, each player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIBSIG_HOST, "Sibsig Host", "{4}{B}", &["Zombie"], 2, 6).with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::EachPlayer,
            count: Amount::Fixed(3),
        })
        .with_text("When this creature enters, each player mills three cards."),
    )
}
