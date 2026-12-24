use crate::helpers::*;
use crate::ids::STONYBROOK_ANGLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stonybrook Angler: {1}{U}, {T}: You may tap or untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONYBROOK_ANGLER,
        "Stonybrook Angler",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("{1}{U}, {T}: You may tap or untap target creature."),
    )
}
