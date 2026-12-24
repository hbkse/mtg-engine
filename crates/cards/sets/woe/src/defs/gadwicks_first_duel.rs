use crate::helpers::*;
use crate::ids::GADWICKS_FIRST_DUEL;
use crate::token_ids::CURSED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Gadwick's First Duel: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create a Cursed Role token attached to up to one target creature. (If you control another Role on it, put that one into the graveyard. Enchanted creature is 1/1.)
// II — Scry 2.
// III — When you next cast an instant or sorcery spell with mana value 3 or less this turn, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::saga(GADWICKS_FIRST_DUEL, "Gadwick's First Duel", "{1}{U}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::creature().optional()],
                create_role(CURSED, Objects::Target(0)),
            )
            .with_text("I — Create a Cursed Role token attached to up to one target creature."),
        )
        .with_ability(Ability::chapter(&[2], vec![], Effect::scry(2)).with_text("II — Scry 2."))
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                // Rule 603.7a: a delayed triggered ability; 707.10c: the
                // copy may get new targets.
                Effect::Delayed {
                    at: DelayedAt::YouNextCast(instant_or_sorcery_spell().max_mana_value(3)),
                    effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                    targets: vec![],
                    this_turn: true,
                },
            )
            .with_text("III — When you next cast an instant or sorcery spell with mana value 3 or less this turn, copy that spell. You may choose new targets for the copy."),
        )
}
