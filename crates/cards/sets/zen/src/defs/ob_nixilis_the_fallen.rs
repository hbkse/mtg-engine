use crate::helpers::*;
use crate::ids::OB_NIXILIS_THE_FALLEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Ob Nixilis, the Fallen: Landfall — Whenever a land you control enters, you may have target player lose 3 life. If you do, put three +1/+1 counters on Ob Nixilis.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OB_NIXILIS_THE_FALLEN,
        "Ob Nixilis, the Fallen",
        "{3}{B}{B}",
        &["Demon"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::player()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    lose(3, PlayerRef::Target(0)),
                    put_counters(Objects::This, CounterKind::PlusOnePlusOne, 3),
                ])),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may have target player lose 3 life. If you do, put three +1/+1 counters on Ob Nixilis."),
    )
}
