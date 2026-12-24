use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::ids::BURNOUT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Burnout: Counter target instant spell if it's blue.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURNOUT, "Burnout", "{1}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_type(CardType::Instant),
        )],
        then_draw_next_upkeep(Effect::when(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::spell().color(Color::Blue),
            },
            Effect::counter(0),
        )),
    )
}
