use crate::helpers::*;
use crate::ids::VIZIER_OF_THE_TRUE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// You may exert this creature as it attacks. (It won't untap during your next untap step.)
// Whenever you exert a creature, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIZIER_OF_THE_TRUE,
        "Vizier of the True",
        "{3}{W}",
        &["Human", "Cleric"],
        3,
        2,
    )
    .with_ability(Ability::exert_as_it_attacks())
    .with_ability(
        Ability::triggered(
            Trigger::exerts(Who::You),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever you exert a creature, tap target creature an opponent controls."),
    )
}
