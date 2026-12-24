use crate::ids::EXECUTE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Execute: Destroy target white creature. It can't be regenerated.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXECUTE, "Execute", "{2}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().color(Color::White),
        )],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
            Effect::draw(1),
        ]),
    )
}
