use crate::helpers::*;
use crate::ids::DAWNFEATHER_EAGLE;
use mtg_engine_core::ability::{Ability, Keyword, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Dawnfeather Eagle: Flying
// When this creature enters, creatures you control get +1/+1 and gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAWNFEATHER_EAGLE, "Dawnfeather Eagle", "{4}{W}", &["Bird"], 3, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                pump_team(1, 1),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Vigilance),
            ]))
            .with_text("When this creature enters, creatures you control get +1/+1 and gain vigilance until end of turn."),
        )
}
