use crate::ids::U_S_S_EXCELSIOR_CUTTING_EDGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// U.S.S. Excelsior, Cutting Edge: When U.S.S. Excelsior enters, destroy target tapped creature an opponent controls.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
// 8+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        U_S_S_EXCELSIOR_CUTTING_EDGE,
        "U.S.S. Excelsior, Cutting Edge",
        "{3}{W}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(4, 4)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls().tapped(true),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "When U.S.S. Excelsior enters, destroy target tapped creature an opponent controls.",
        ),
    )
    .with_ability(Ability::station())
    .station_symbol(8, vec![Ability::Keyword(Keyword::Flying)], true)
}
