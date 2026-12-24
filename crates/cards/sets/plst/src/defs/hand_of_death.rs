use crate::ids::HAND_OF_DEATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hand of Death: Destroy target nonblack creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HAND_OF_DEATH, "Hand of Death", "{2}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Black),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
