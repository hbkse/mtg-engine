use crate::helpers::*;
use crate::ids::THE_LORD_OF_PAIN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Lord of Pain: Menace
// Your opponents can't gain life.
// Whenever a player casts their first spell each turn, choose another target player. The Lord of Pain deals damage equal to that spell's mana value to the chosen player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_LORD_OF_PAIN,
        "The Lord of Pain",
        "{3}{B}{R}",
        &["Human", "Assassin"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::Static(StaticAbility::cant_gain_life(
        Who::Opponent,
    )))
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::Any, ObjectFilter::spell(), 1),
            // "Another": a player other than the one who cast the spell.
            vec![TargetSpec::player_who(Condition::Not(Box::new(
                Condition::SamePlayer(PlayerRef::ThatPlayer, PlayerRef::Triggering),
            )))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: that_spells_mana_value(),
            },
        )
        .with_text("Whenever a player casts their first spell each turn, choose another target player. The Lord of Pain deals damage equal to that spell's mana value to the chosen player."),
    )
}
