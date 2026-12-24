use crate::helpers::*;
use crate::ids::TIDEFORCE_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tideforce Elemental: {U}, {T}: You may tap or untap another target creature.
// Landfall — Whenever a land you control enters, you may untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDEFORCE_ELEMENTAL,
        "Tideforce Elemental",
        "{2}{U}",
        &["Elemental"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::creature().other()],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("{U}, {T}: You may tap or untap another target creature."),
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Untap(Objects::This)),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may untap this creature."),
    )
}
