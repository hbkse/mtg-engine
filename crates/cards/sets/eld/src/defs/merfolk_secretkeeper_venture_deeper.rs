use crate::ids::MERFOLK_SECRETKEEPER_VENTURE_DEEPER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Merfolk Secretkeeper:
// // Venture Deeper: Target player mills four cards. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_SECRETKEEPER_VENTURE_DEEPER,
        "Merfolk Secretkeeper",
        "{U}",
        &["Merfolk", "Wizard"],
        0,
        4,
    )
    .with_adventure(
        CardDefinition::sorcery(MERFOLK_SECRETKEEPER_VENTURE_DEEPER, "Venture Deeper", "{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(4),
                },
            ),
    )
}
