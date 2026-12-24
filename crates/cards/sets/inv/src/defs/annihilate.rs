use crate::ids::ANNIHILATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Annihilate: Destroy target nonblack creature. It can't be regenerated.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANNIHILATE, "Annihilate", "{3}{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Black),
        )],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
            Effect::draw(1),
        ]),
    )
}
