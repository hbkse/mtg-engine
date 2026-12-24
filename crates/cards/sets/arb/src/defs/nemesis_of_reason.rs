use crate::ids::NEMESIS_OF_REASON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Nemesis of Reason: Whenever this creature attacks, defending player mills ten cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEMESIS_OF_REASON,
        "Nemesis of Reason",
        "{3}{U}{B}",
        &["Leviathan", "Horror"],
        3,
        7,
    )
    .with_ability(
        Ability::when_attacks(Effect::Mill {
            player: PlayerRef::DefendingPlayer,
            count: Amount::Fixed(10),
        })
        .with_text("Whenever this creature attacks, defending player mills ten cards."),
    )
}
