//! Mutate (rule 702.140): "Mutate [cost]" means "You may pay [cost] rather
//! than pay this spell's mana cost. If you do, it becomes a mutating
//! creature spell and targets a non-Human creature with the same owner as
//! this spell" (702.140a).
//!
//! - The alternative cost (118.9, 601.2b / 601.2f-h, chosen with
//!   `AlternativeCost::Mutate`): extension point `mechanics::alternative_cost`
//!   ([`cost`]). The mana value doesn't change (118.9c).
//! - `GameObject::mutating` says it's a mutating creature spell, from the
//!   proposal on ([`begin_casting`]); it has the target then ([`targets`],
//!   read by `cast_spell`). A copy of the spell is one too (707.10).
//! - 702.140b / 608.3b: with its target illegal it ceases to be one as it
//!   begins resolving, and resolves as any creature spell ([`cease`]).
//! - 702.140c / 608.3d: otherwise it merges with the target, on top or
//!   under it as its controller chooses ([`resolve`]); what a merged
//!   permanent is, is `mechanics::merge`. 702.140f: effects on the spell go
//!   on applying to the permanent.
//! - 702.140d: `GameEvent::Mutated` ("whenever a creature mutates").
//! - "The number of times this creature has mutated": a permanent has
//!   mutated once for each component after its first
//!   (`Quantity::TimesMutated`).

use crate::ability::{Ability, Trigger};
use crate::action::{AlternativeCost, GameAction, Payment};
use crate::card::CardDefinition;
use crate::effect::{Amount, Objects, Quantity};
use crate::engine::ask::{Shown, ask};
use crate::engine::{triggers, zones};
use crate::error::InvalidAction;
use crate::event::{EventFilter, EventKind, GameEvent};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::object::GameObject;
use crate::state::{Decision, EffectChoice, GameState};
use crate::target::{ControllerFilter, ObjectFilter, TargetSpec};
use std::sync::Arc;

impl CardDefinition {
    /// "Mutate [cost]" (rule 702.140a).
    pub fn mutate(self, cost: &str) -> CardDefinition {
        let cost = ManaCost::parse(cost).expect("bad mutate cost");
        self.with_ability(Ability::Mutate(cost))
    }
}

impl Ability {
    /// "You may cast this card from your graveyard using its mutate
    /// ability" (rules 601.3b, 702.140a).
    pub fn mutate_from_graveyard() -> Ability {
        Ability::CastFromGraveyardUsing(AlternativeCost::Mutate)
    }
}

impl Trigger {
    /// "Whenever [a creature] mutates" (rule 702.140d).
    pub fn mutates(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Mutated).object(what))
    }

    /// "Whenever this creature mutates".
    pub fn this_mutates() -> Trigger {
        Trigger::mutates(ObjectFilter::attached_self())
    }
}

impl Amount {
    /// "The number of times this creature has mutated".
    pub fn times_this_mutated() -> Amount {
        Amount::Quantity {
            of: Objects::This,
            what: Quantity::TimesMutated,
        }
    }
}

impl GameObject {
    /// How many times this creature has mutated, now or as it last existed.
    pub fn times_mutated(&self) -> usize {
        let merged = self.merged.as_ref();
        merged.map_or(0, |m| m.components.len() - 1)
    }
}

/// Rule 702.140a: the mutate cost among `abilities`.
pub(crate) fn cost(abilities: &[Ability]) -> Result<ManaCost, InvalidAction> {
    abilities
        .iter()
        .find_map(|a| match a {
            Ability::Mutate(cost) => Some(cost.clone()),
            _ => None,
        })
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: msg!("errors-no-mutate"),
        })
}

/// Rules 702.140a / 601.2b: cast for its mutate cost, the card being cast is
/// a mutating creature spell from the proposal on.
pub(crate) fn begin_casting(s: &mut GameState, card: ObjectId, payment: &Payment) {
    if payment.alternative == Some(AlternativeCost::Mutate)
        && let Some(o) = s.object_mut(card)
    {
        o.mutating = true;
    }
}

/// Rule 702.140a: what a mutating creature spell `owner` owns targets: a
/// non-Human creature they own.
fn target(owner: PlayerId) -> TargetSpec {
    TargetSpec::object(
        ObjectFilter::creature()
            .not_subtype("Human")
            .owned_by(ControllerFilter::Specific(owner)),
    )
}

/// The targets of the spell `o` if it's a mutating creature spell, being
/// cast or on the stack.
pub(crate) fn targets(o: &GameObject) -> Option<Vec<TargetSpec>> {
    o.mutating.then(|| vec![target(o.owner)])
}

/// Rule 702.140b: the spell `id` ceases to be a mutating creature spell.
pub(crate) fn cease(s: &mut GameState, id: ObjectId) {
    if let Some(o) = s.object_mut(id) {
        o.mutating = false;
        let name = s.name_arg(id);
        s.log(msg!("log-ceases-to-be-mutating", card = name));
    }
}

/// Rules 702.140c / 608.3d: the resolving mutating creature spell `spell`
/// merges with its target `host`; `player`, its controller, chooses where.
pub(crate) fn resolve(s: &mut GameState, spell: ObjectId, host: ObjectId, player: PlayerId) {
    let question = Decision::EffectChoice {
        player,
        choice: EffectChoice::MutateOver {
            card: spell,
            creature: host,
        },
    };
    let Some(on_top) = ask(s, question, Shown::Now, |_, answer| match answer {
        GameAction::ChooseOption { option, .. } if *option <= 1 => Ok(*option == 0),
        _ => Err(InvalidAction::NoDecisionPending),
    }) else {
        return;
    };
    let names = (s.name_arg(spell), s.name_arg(host));
    let Some(old) = zones::spell_merges(s, spell, host) else {
        return;
    };
    // Rules 608.3f / 707.10f: a copy of a permanent spell becomes a token.
    let card = match old.is_copy {
        true => {
            let mut token = (*old.card).clone();
            token.is_token = true;
            Arc::new(token)
        }
        false => old
            .original_card
            .clone()
            .unwrap_or_else(|| old.card.clone()),
    };
    let (player, (card_name, creature)) = (s.player_arg(player), names);
    s.log(match on_top {
        true => msg!(
            "log-mutates-over",
            player = player,
            card = card_name,
            creature = creature
        ),
        false => msg!(
            "log-mutates-under",
            player = player,
            card = card_name,
            creature = creature
        ),
    });
    crate::mechanics::merge::merge(s, host, card, on_top);
    // Rule 702.140d.
    triggers::fire(s, GameEvent::Mutated { object: host });
}
