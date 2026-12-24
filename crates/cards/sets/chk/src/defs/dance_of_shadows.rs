use crate::helpers::*;
use crate::ids::DANCE_OF_SHADOWS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Dance of Shadows: Creatures you control get +1/+0 and gain fear until end of turn. (They can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DANCE_OF_SHADOWS, "Dance of Shadows", "{3}{B}{B}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::seq(vec![
                pump_team(1, 0),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Fear),
            ]),
        )
}
