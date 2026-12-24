use crate::helpers::instant_or_sorcery_spell;
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

/// A 2/2 blue and red Demon Horror creature token named Blue Horror with
/// "Whenever you cast an instant or sorcery spell, this token deals 1 damage
/// to any target."
pub fn token() -> CardDefinition {
    creature("Blue Horror", &[Color::Blue, Color::Red], &["Demon", "Horror"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, instant_or_sorcery_spell()),
            vec![TargetSpec::any_target()],
            Effect::damage(1, DamageTo::Target(0)),
        )
        .with_text(
            "Whenever you cast an instant or sorcery spell, this creature deals 1 damage to any target.",
        ),
    )
}
