//! Blitz (rule 702.152): "Blitz [cost]" means "You may cast this card by
//! paying [cost] rather than its mana cost," "If this spell's blitz cost
//! was paid, sacrifice the permanent this spell becomes at the beginning of
//! the next end step," and "As long as this permanent's blitz cost was
//! paid, it has haste and 'When this permanent is put into a graveyard from
//! the battlefield, draw a card.'"
//!
//! - The keyword is `Ability::Blitz` (its cost may have parts that aren't
//!   mana, "Blitz—{2}{B}{B}, Pay 2 life"), written with
//!   [`CardDefinition::blitz`] / [`CardDefinition::blitz_with`], which add
//!   the third ability with it.
//! - Casting for the blitz cost: `AlternativeCost::Blitz` (118.9, 601.2b,
//!   601.2f-h), from wherever the card may be cast; "you may cast this card
//!   from your graveyard using its blitz ability" is
//!   `Ability::CastFromGraveyardUsing(AlternativeCost::Blitz)`
//!   ([`Ability::blitz_from_graveyard`], 601.3). The blitz cost replaces the
//!   mana cost (118.9a, extension point `mechanics::alternative_cost`,
//!   [`cost`]); the spell and the permanent it becomes remember it
//!   (`GameObject::alternative_cost_paid`, 400.7d).
//! - Rule 608.3g: the delayed triggered ability is created as the permanent
//!   is put onto the battlefield (extension point
//!   `mechanics::entered_from_stack`, [`entered_from_stack`]); it sacrifices
//!   the permanent (603.7c: if it's still there).
//! - The haste and the "dies: draw a card" ability are a static ability of
//!   the permanent conditioned on `Condition::AlternativeCostPaid(Blitz)`
//!   (layer 6, 613.1f: a permanent that loses its abilities loses them).
//! - A spell given blitz as it's cast ([`Ability::blitz_equal_to_mana_cost`],
//!   610.5) gets the third ability as the permanent it becomes enters. With
//!   blitz of its own too (702.152b), the caster says which cost they pay
//!   (`Payment::alternative_instance`); either way the permanent has haste
//!   and one "dies: draw a card".

use crate::ability::{Ability, Cost, Keyword, KeywordCost, StaticAbility, Trigger};
use crate::action::AlternativeCost;
use crate::card::CardDefinition;
use crate::effect::{Condition, Effect, Objects};
use crate::error::InvalidAction;
use crate::ids::ObjectId;
use crate::mana::ManaCost;
use crate::state::{DelayedAt, DelayedTrigger, GameState};
use crate::target::{ObjectFilter, Target};

impl CardDefinition {
    /// "Blitz [cost]" (rule 702.152a): the keyword and its static ability
    /// "as long as this permanent's blitz cost was paid, it has haste and
    /// 'When this creature dies, draw a card.'"
    pub fn blitz(self, cost: &str) -> CardDefinition {
        self.blitz_with(cost, vec![])
    }

    /// "Blitz—[mana], [other costs]" (rule 702.152a): a blitz cost with
    /// parts that aren't mana ("Blitz—{2}{B}{B}, Pay 2 life"), paid with it.
    pub fn blitz_with(self, cost: &str, additional: Vec<Cost>) -> CardDefinition {
        let cost = KeywordCost::Mana(ManaCost::parse(cost).expect("bad blitz cost"));
        let paid = || Condition::AlternativeCostPaid(AlternativeCost::Blitz);
        let grants = given().map(|ability| {
            Ability::as_long_as(
                paid(),
                StaticAbility::GrantAbility {
                    filter: ObjectFilter::attached_self(),
                    ability: Box::new(ability),
                },
            )
        });
        let mut def = self.with_ability(Ability::Blitz { cost, additional });
        def.abilities.extend(grants);
        def
    }
}

/// Rule 702.152a: what the permanent has as long as its blitz cost was paid.
fn given() -> [Ability; 2] {
    let draw = Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1))
        .with_text("When this creature dies, draw a card.");
    [Ability::Keyword(Keyword::Haste), draw]
}

impl Ability {
    /// "Each [spell] you cast has blitz. The blitz cost is equal to its mana
    /// cost" (rules 702.152a, 604.1), for `StaticAbility::SpellsYouCastHave`;
    /// a card with no mana cost can't be cast for it (118.6).
    pub fn blitz_equal_to_mana_cost() -> Ability {
        Ability::Blitz {
            cost: KeywordCost::ItsManaCost,
            additional: vec![],
        }
    }

    /// "You may cast this card from your graveyard using its blitz ability"
    /// (rules 601.3, 702.152a).
    pub fn blitz_from_graveyard() -> Ability {
        Ability::CastFromGraveyardUsing(AlternativeCost::Blitz)
    }
}

/// Rule 702.152a: the blitz cost (and its parts that aren't mana) replaces
/// the mana cost (118.9a); `abilities` are the card's abilities as it's
/// cast. With several (702.152b), the caster announces which (`instance`, 601.2b).
pub(crate) fn cost(
    abilities: &[Ability],
    def: &CardDefinition,
    instance: Option<usize>,
) -> Result<(ManaCost, Vec<Cost>), InvalidAction> {
    let (cost, additional) = *instances(abilities)
        .get(instance.unwrap_or(0))
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-blitz", card = crate::i18n::Arg::name(&def.name)),
        })?;
    // Rule 118.6: "equal to its mana cost" with no mana cost can't be paid.
    let mana = cost
        .for_card(def)
        .ok_or_else(|| InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!(
                "errors-no-mana-cost",
                card = crate::i18n::Arg::name(&def.name)
            ),
        })?;
    Ok((mana, additional.clone()))
}

/// The blitz abilities among `abilities`, in order (rule 118.9a: the
/// payment's `alternative_instance` counts them).
pub(crate) fn instances(abilities: &[Ability]) -> Vec<(&KeywordCost, &Vec<Cost>)> {
    abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Blitz { cost, additional } => Some((cost, additional)),
            _ => None,
        })
        .collect()
}

/// Rule 608.3g: as the permanent a spell cast for its blitz cost became is
/// put onto the battlefield, blitz's delayed triggered ability is created:
/// "sacrifice the permanent this spell becomes at the beginning of the
/// next end step" (702.152a). Its source and controller are the
/// permanent's (603.7g).
pub(crate) fn entered_from_stack(s: &mut GameState, permanent: ObjectId) {
    let Some(obj) = s.object(permanent) else {
        return;
    };
    if obj.alternative_cost_paid != Some(AlternativeCost::Blitz) {
        return;
    }
    let controller = obj.controller;
    // Rules 702.152a / 400.7b: blitz the spell was given as it was cast gives
    // the permanent it became the rest of the ability; a card with blitz of
    // its own has it printed.
    if instances(&obj.card.abilities).is_empty() {
        crate::engine::casting::grant_for_the_game(s, permanent, given().to_vec());
    }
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
        effect: Effect::sacrifice(Objects::Target(0)),
        this_turn: false,
        x: 0,
        source_transformations: None,
        target_specs: vec![],
        created_turn: s.turn.number,
    });
}
