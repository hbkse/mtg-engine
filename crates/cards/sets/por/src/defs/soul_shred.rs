use crate::ids::SOUL_SHRED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul Shred: Soul Shred deals 3 damage to target nonblack creature. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOUL_SHRED, "Soul Shred", "{3}{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Black),
        )],
        Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(3)]),
    )
}
