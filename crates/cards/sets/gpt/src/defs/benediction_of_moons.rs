use crate::ids::BENEDICTION_OF_MOONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Benediction of Moons: You gain 1 life for each player.
// Haunt (When this spell card is put into a graveyard after resolving, exile it haunting target creature.)
// When the creature this card haunts dies, you gain 1 life for each player.
pub fn card() -> CardDefinition {
    // One life gain of N, N being the number of players (a single event).
    let gain = || Effect::GainLife {
        player: PlayerRef::Controller,
        amount: Amount::CountPlayers {
            players: PlayerRef::EachPlayer,
            condition: Box::new(Condition::All(vec![])),
        },
    };
    CardDefinition::sorcery(BENEDICTION_OF_MOONS, "Benediction of Moons", "{W}")
        .spell(vec![], gain())
        .with_ability(Ability::haunt_spell())
        .with_ability(
            Ability::when_haunted_dies(vec![], gain()).with_text(
                "When the creature this card haunts dies, you gain 1 life for each player.",
            ),
        )
}
