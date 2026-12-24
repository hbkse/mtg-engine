use crate::helpers::*;
use crate::ids::HUNTER_OF_EYEBLIGHTS;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hunter of Eyeblights: When this creature enters, put a +1/+1 counter on target creature you don't control.
// {2}{B}, {T}: Destroy target creature with a counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNTER_OF_EYEBLIGHTS,
        "Hunter of Eyeblights",
        "{3}{B}{B}",
        &["Elf", "Assassin"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, put a +1/+1 counter on target creature you don't control.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::Tap],
            // Counters of any kind (rulings).
            vec![TargetSpec::object(
                ObjectFilter::creature().with_any_counter(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}{B}, {T}: Destroy target creature with a counter on it."),
    )
}
