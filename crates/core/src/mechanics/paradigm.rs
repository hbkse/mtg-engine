//! Paradigm (rule 702.192): two spell abilities of an instant or sorcery.
//!
//! Rule 702.192a: "Paradigm" means "If this is the first time a spell you
//! control with this spell's name has resolved this game, at the beginning
//! of each of your precombat main phases for the rest of the game, create a
//! copy of this object in exile. You may cast the copy without paying its
//! mana cost" and "Exile this spell."
//!
//! Built as instructions the spell follows after its own (rule 608.2c,
//! through the extension point `mechanics::spell_resolution_instructions`):
//! "exile this spell" (`Effect::Exile` of the spell), then, the first time,
//! a delayed triggered ability for the rest of the game
//! (`DelayedAt::WheneverForRestOfGame`, rule 603.7b) about the spell itself,
//! whose effect is `Effect::CastCopyInExile` (rule 707.12: the copy may be
//! cast; one not cast ceases to exist, 704.5e). The spell is copied as it
//! last existed (608.2h): what became of its card doesn't matter (the cards'
//! rulings), nor that it had none (a copy of a paradigm spell). Whether a spell with the name has
//! resolved before is `Player::resolved_spell_names`, recorded as each
//! spell resolves.
//!
//! Cards write it as `.with_keywords(&[Keyword::Paradigm])` on the spell.

use crate::ability::{Keyword, Trigger, Who};
use crate::card::CardDefinition;
use crate::effect::{Effect, Objects};
use crate::ids::{ObjectId, PlayerId};
use crate::name::Name;
use crate::state::{DelayedAt, GameState, Outcome};
use crate::turn::Step;

/// The instructions paradigm adds after the spell's own as `spell`, `card`,
/// which `controller` controls, resolves (rule 702.192a). Asked before this
/// resolution is recorded, so "the first time" means no spell with its
/// name resolved for `controller` before.
pub(crate) fn instructions_after(
    s: &GameState,
    spell: ObjectId,
    card: &CardDefinition,
    controller: PlayerId,
) -> Vec<Effect> {
    if !card
        .abilities
        .iter()
        .any(|a| matches!(a, crate::ability::Ability::Keyword(Keyword::Paradigm)))
    {
        return vec![];
    }
    let first = !s
        .player(controller)
        .resolved_spell_names
        .iter()
        .any(|n| card.has_name(n));
    let exile = Effect::exile(Objects::This);
    if !first {
        return vec![exile];
    }
    // The delayed ability is about the spell alone (its targets are left out).
    vec![
        Effect::Known(vec![(Name::new("this spell"), Outcome::of(vec![spell]))]),
        exile,
        Effect::TargetWindow(Some((0, 0))),
        Effect::Delayed {
            at: DelayedAt::WheneverForRestOfGame(Box::new(Trigger::step_begins(
                Step::PrecombatMain,
                Who::You,
            ))),
            effect: Box::new(Effect::CastCopyInExile(Objects::named("this spell"))),
            targets: vec![],
            this_turn: false,
        },
        Effect::TargetWindow(None),
    ]
}

/// Rule 702.192a: `controller`'s spell named as `card` resolved.
pub(crate) fn record_resolution(s: &mut GameState, card: &CardDefinition, controller: PlayerId) {
    let names = &mut s.player_mut(controller).resolved_spell_names;
    if !names.contains(&card.name) {
        names.push(card.name.clone());
    }
}
