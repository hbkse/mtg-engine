use crate::helpers::*;
use crate::ids::HIDEOUS_END;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hideous End: Destroy target nonblack creature. Its controller loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HIDEOUS_END, "Hideous End", "{1}{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Black),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            lose(2, PlayerRef::ControllerOfTarget(0)),
        ]),
    )
}
