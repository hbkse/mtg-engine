use crate::helpers::*;
use crate::ids::ANGEL_OF_THE_DAWN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Angel of the Dawn: Flying
// When this creature enters, creatures you control get +1/+1 and gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANGEL_OF_THE_DAWN, "Angel of the Dawn", "{4}{W}", &["Angel"], 3, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                pump_team(1, 1),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Vigilance),
            ]))
            .with_text("When this creature enters, creatures you control get +1/+1 and gain vigilance until end of turn."),
        )
}
