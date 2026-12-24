use crate::ids::DOOM_BLADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Doom Blade: Destroy target nonblack creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DOOM_BLADE, "Doom Blade", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Black),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
