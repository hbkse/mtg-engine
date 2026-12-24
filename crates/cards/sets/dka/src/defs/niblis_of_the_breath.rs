use crate::helpers::*;
use crate::ids::NIBLIS_OF_THE_BREATH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Niblis of the Breath: Flying
// {U}, {T}: You may tap or untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIBLIS_OF_THE_BREATH,
        "Niblis of the Breath",
        "{2}{U}",
        &["Spirit"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("{U}, {T}: You may tap or untap target creature."),
    )
}
