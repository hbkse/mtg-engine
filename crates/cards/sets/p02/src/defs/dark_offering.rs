use crate::ids::DARK_OFFERING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dark Offering: Destroy target nonblack creature. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DARK_OFFERING, "Dark Offering", "{4}{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Black),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(3),
        ]),
    )
}
