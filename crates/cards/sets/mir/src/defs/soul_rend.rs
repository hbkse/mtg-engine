use crate::helpers::*;
use crate::ids::SOUL_REND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul Rend: Destroy target creature if it's white. A creature destroyed this way can't be regenerated.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOUL_REND, "Soul Rend", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().color(Color::White),
                },
                Effect::destroy_no_regeneration(Objects::Target(0)),
            ),
            draw_next_upkeep(),
        ]),
    )
}
