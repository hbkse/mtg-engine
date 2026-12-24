use crate::ids::CENTAUR_PEACEMAKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Centaur Peacemaker: When this creature enters, each player gains 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CENTAUR_PEACEMAKER,
        "Centaur Peacemaker",
        "{1}{G}{W}",
        &["Centaur", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::GainLife {
                player: PlayerRef::ThatPlayer,
                amount: Amount::Fixed(4),
            }),
        })
        .with_text("When this creature enters, each player gains 4 life."),
    )
}
