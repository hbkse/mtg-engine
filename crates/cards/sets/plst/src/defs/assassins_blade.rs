use crate::helpers::*;
use crate::ids::ASSASSINS_BLADE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Assassin's Blade: Cast this spell only during the declare attackers step and only if you've been attacked this step.
// Destroy target nonblack attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ASSASSINS_BLADE, "Assassin's Blade", "{1}{B}")
        .with_ability(cast_only_if_attacked_this_step())
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black).attacking(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
