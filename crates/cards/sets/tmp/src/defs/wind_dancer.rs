use crate::ids::WIND_DANCER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wind Dancer: Flying
// {T}: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WIND_DANCER, "Wind Dancer", "{1}{U}", &["Faerie"], 1, 1)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Flying),
            )
            .with_text("{T}: Target creature gains flying until end of turn."),
        )
}
