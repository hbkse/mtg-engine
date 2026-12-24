use crate::helpers::*;
use crate::ids::COSMIC_CRUCIBLE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::turn::Step;

// Cosmic Crucible: At the beginning of your first main phase, add four mana in any combination of colors.
// Whenever you cast a noncreature spell, you may copy it. You may choose new targets for the copy. Do this only once each turn. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COSMIC_CRUCIBLE, "Cosmic Crucible", "{4}{G}{U}")
        .with_ability(
            // Rule 505.1a: the first main phase is the precombat one.
            Ability::triggered(
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                vec![],
                Effect::produce(ManaProduce::any_combination(Amount::Fixed(4))),
            )
            .with_text("At the beginning of your first main phase, add four mana in any combination of colors."),
        )
        .with_ability(
            // Rule 603.2h: it doesn't trigger once a copy was made this turn.
            Ability::triggered(
                Trigger::you_cast(noncreature_spell()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::DoneOnceThisTurn,
                        Effect::copy_spell(Objects::Triggering),
                    ])),
                },
            )
            .do_only_once_each_turn()
            .with_text("Whenever you cast a noncreature spell, you may copy it. You may choose new targets for the copy. Do this only once each turn."),
        )
}
