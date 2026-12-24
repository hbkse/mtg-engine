use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

/// A 1/1 red Elemental that deals damage when it becomes tapped.
pub fn token() -> CardDefinition {
    creature("Elemental", &[Color::Red], &["Elemental"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![TargetSpec::player()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever this creature becomes tapped, it deals 1 damage to target player."),
    )
}
