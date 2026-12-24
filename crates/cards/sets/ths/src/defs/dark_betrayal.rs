use crate::ids::DARK_BETRAYAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dark Betrayal: Destroy target black creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARK_BETRAYAL, "Dark Betrayal", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().color(Color::Black),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
