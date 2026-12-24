use crate::ids::BEFOUL;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color::Black;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Befoul: Destroy target land or nonblack creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::sorcery(BEFOUL, "Befoul", "{2}{B}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            any().with_type(Land),
            any().with_type(Creature).not_color(Black),
        ]))],
        Effect::destroy_no_regeneration(Objects::Target(0)),
    )
}
