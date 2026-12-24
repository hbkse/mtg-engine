use crate::ids::DARK_BANISHING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color::Black;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dark Banishing: Destroy target nonblack creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARK_BANISHING, "Dark Banishing", "{2}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Black),
        )],
        Effect::destroy_no_regeneration(Objects::Target(0)),
    )
}
