//! Dash (rule 702.109): "Dash [cost]" means "You may cast this card by
//! paying [cost] rather than its mana cost," "If this spell's dash cost was
//! paid, return the permanent this spell becomes to its owner's hand at the
//! beginning of the next end step," and "As long as this permanent's dash
//! cost was paid, it has haste." (702.109a).
//!
//! - The keyword is `Ability::Dash`, written with [`CardDefinition::dash`],
//!   which adds the haste static with it.
//! - Casting for the dash cost: `AlternativeCost::Dash` (118.9, 601.2b,
//!   601.2f-h), from wherever the card may be cast. The dash cost replaces the mana cost (118.9a,
//!   extension point `mechanics::alternative_cost`, [`cost`]); the spell
//!   and the permanent it becomes remember it
//!   (`GameObject::alternative_cost_paid`, 400.7d). "Dash costs you pay
//!   cost {2} less" is `StaticAbility::CostReduction` over spells with
//!   `Predicate::AlternativeCostPaid(Dash)` (118.7a; the alternative cost is
//!   announced before the total cost is determined, 601.2b).
//! - Rule 608.3g: the delayed triggered ability is created as the permanent
//!   is put onto the battlefield (extension point
//!   `mechanics::entered_from_stack`, [`entered_from_stack`]); it returns
//!   the permanent to its owner's hand (603.7c: if it's still there; a new
//!   object after a zone change isn't returned, 400.7).
//! - The haste is a static ability of the permanent conditioned on
//!   `Condition::AlternativeCostPaid(Dash)` (layer 6, 613.1f).

use crate::ability::{Ability, Keyword, StaticAbility};
use crate::action::AlternativeCost;
use crate::card::CardDefinition;
use crate::effect::{Condition, Effect, Objects};
use crate::error::InvalidAction;
use crate::ids::ObjectId;
use crate::mana::ManaCost;
use crate::state::{DelayedAt, DelayedTrigger, GameState};
use crate::target::{ObjectFilter, Target};

impl CardDefinition {
    /// "Dash [cost]" (rule 702.109a): the keyword and its static ability
    /// "as long as this permanent's dash cost was paid, it has haste."
    pub fn dash(self, cost: &str) -> CardDefinition {
        let cost = ManaCost::parse(cost).expect("bad dash cost");
        self.with_ability(Ability::Dash(cost))
            .with_ability(Ability::as_long_as(
                Condition::AlternativeCostPaid(AlternativeCost::Dash),
                StaticAbility::GrantAbility {
                    filter: ObjectFilter::attached_self(),
                    ability: Box::new(Ability::Keyword(Keyword::Haste)),
                },
            ))
    }
}

/// Rule 702.109a: the dash cost replaces the mana cost (118.9a);
/// `abilities` are the card's abilities as it's cast.
pub(crate) fn cost(abilities: &[Ability], def: &CardDefinition) -> Result<ManaCost, InvalidAction> {
    abilities
        .iter()
        .find_map(|a| match a {
            Ability::Dash(cost) => Some(cost.clone()),
            _ => None,
        })
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-dash", card = crate::i18n::Arg::name(&def.name)),
        })
}

/// Rule 608.3g: as the permanent a spell cast for its dash cost became is
/// put onto the battlefield, dash's delayed triggered ability is created:
/// "return the permanent this spell becomes to its owner's hand at the
/// beginning of the next end step" (702.109a). Its source and controller
/// are the permanent's (603.7g).
pub(crate) fn entered_from_stack(s: &mut GameState, permanent: ObjectId) {
    let Some(obj) = s.object(permanent) else {
        return;
    };
    if obj.alternative_cost_paid != Some(AlternativeCost::Dash) {
        return;
    }
    let controller = obj.controller;
    let source_name = s.name_of(permanent);
    s.delayed_triggers.push(DelayedTrigger {
        outer_roles: Default::default(),
        source_found: None,
        key: None,
        origin: s.resolving_origin(),
        controller,
        source: permanent,
        source_name,
        at: DelayedAt::NextEndStep,
        targets: vec![Target::Object(permanent)],
        effect: Effect::ReturnToHand(Objects::Target(0)),
        this_turn: false,
        x: 0,
        source_transformations: None,
        target_specs: vec![],
        created_turn: s.turn.number,
    });
}
