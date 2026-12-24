use crate::ids::POWER_MATRIX;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Power Matrix: {T}: Target creature gets +1/+1 and gains flying, first strike, and trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(POWER_MATRIX, "Power Matrix", "{4}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ]),
        )
        .with_text("{T}: Target creature gets +1/+1 and gains flying, first strike, and trample until end of turn."),
    )
}
