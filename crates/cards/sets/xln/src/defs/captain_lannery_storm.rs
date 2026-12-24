use crate::helpers::*;
use crate::ids::CAPTAIN_LANNERY_STORM;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Captain Lannery Storm: Haste
// Whenever Captain Lannery Storm attacks, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Whenever you sacrifice a Treasure, Captain Lannery Storm gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_LANNERY_STORM,
        "Captain Lannery Storm",
        "{2}{R}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_attacks(Effect::create_tokens(
            token("xln", token_ids::TREASURE),
            1,
        ))
        .with_text("Whenever Captain Lannery Storm attacks, create a Treasure token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control().subtype("Treasure")),
            vec![],
            Effect::pump_self(1, 0),
        )
        .with_text("Whenever you sacrifice a Treasure, Captain Lannery Storm gets +1/+0 until end of turn."),
    )
}
