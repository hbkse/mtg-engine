use crate::helpers::*;
use crate::ids::SILUMGAR_THE_DRIFTING_DEATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Silumgar, the Drifting Death: Flying, hexproof
// Whenever a Dragon you control attacks, creatures defending player controls get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILUMGAR_THE_DRIFTING_DEATH, "Silumgar, the Drifting Death", "{4}{U}{B}", &["Dragon"], 3, 7)
    .legendary().with_keywords(&[Keyword::Flying, Keyword::Hexproof])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().subtype("Dragon")),
            vec![],
            Effect::Pump { what: Objects::Matching(opponents_creatures()), power: Amount::Fixed(-1), toughness: Amount::Fixed(-1) },
        )
        .with_text("Whenever a Dragon you control attacks, creatures defending player controls get -1/-1 until end of turn."),
    )
}
