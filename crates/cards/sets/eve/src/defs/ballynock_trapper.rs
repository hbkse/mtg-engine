use crate::ids::BALLYNOCK_TRAPPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Ballynock Trapper: {T}: Tap target creature.
// Whenever you cast a white spell, you may untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALLYNOCK_TRAPPER,
        "Ballynock Trapper",
        "{3}{W}",
        &["Kithkin", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{T}: Tap target creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::White)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Untap(Objects::This)),
            },
        )
        .with_text("Whenever you cast a white spell, you may untap this creature."),
    )
}
