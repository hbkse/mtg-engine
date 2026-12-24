//! Cleave (rule 702.148): "Cleave [cost]" means "You may cast this spell by
//! paying [cost] rather than paying its mana cost" and "If this spell's
//! cleave cost was paid, change its text by removing all text found within
//! square brackets in the spell's rules text" (702.148a), the second a
//! text-changing effect (702.148b, 612).
//!
//! How it's built: the card carries its cleaved version, the spell without
//! the bracketed words (`CardDefinition::with_cleave`, `Ability::Cleave`).
//! Cast with `AlternativeCost::Cleave` (extension point
//! `mechanics::alternative_cost`, [`cost`]), the card has the cleaved
//! version's characteristics from the moment it's proposed ([`begin_casting`],
//! as a prototyped card has its prototype's, 601.2b-c: its targets are the
//! cleaved text's) and keeps them on the stack ([`keeps_characteristics`]);
//! anywhere else it's the printed card again. A copy of the spell copies
//! the cleaved text (707.10: it has the original's choices, the cleave
//! cost paid included).
//!
//! The same three functions serve every alternative cost that changes the
//! spell's text (rule 612): overload too (702.96a-c, `mechanics::overload`),
//! through [`text_changed_version`].

use crate::ability::{Ability, Cost, SpellAbility};
use crate::action::AlternativeCost;
use crate::card::CardDefinition;
use crate::effect::Effect;
use crate::error::InvalidAction;
use crate::ids::ObjectId;
use crate::mana::ManaCost;
use crate::object::GameObject;
use crate::state::GameState;
use crate::target::TargetSpec;
use crate::zone::Zone;
use std::sync::Arc;

impl CardDefinition {
    /// "Cleave [cost]" (rule 702.148a): `targets` and `effect` are the spell
    /// with the bracketed words removed (call it after `.spell(..)`).
    pub fn with_cleave(self, cost: &str, targets: Vec<TargetSpec>, effect: Effect) -> Self {
        let cleaved = self.with_spell_replaced(targets, effect);
        self.with_ability(Ability::Cleave {
            cost: ManaCost::parse(cost).expect("bad cleave cost"),
            cleaved: Box::new(cleaved),
        })
    }

    /// This card with its spell ability replaced by one with `targets` and
    /// `effect` (its other abilities kept): the version a text-changing
    /// alternative cost casts (rule 612).
    pub(crate) fn with_spell_replaced(&self, targets: Vec<TargetSpec>, effect: Effect) -> Self {
        let mut changed = self.clone();
        let abilities: Vec<Ability> = changed
            .abilities
            .iter()
            .filter(|a| !matches!(a, Ability::Spell(_)))
            .cloned()
            .chain(std::iter::once(Ability::Spell(SpellAbility::new(
                targets, effect,
            ))))
            .collect();
        changed.abilities = abilities.into();
        changed
    }

    /// Rule 702.148a: the cleave cost and the cleaved version, if the card
    /// has cleave.
    pub fn cleave(&self) -> Option<(&ManaCost, &CardDefinition)> {
        self.text_changed_version(AlternativeCost::Cleave)
    }

    /// Rule 612: the cost and the version of the card that casting it with
    /// `alternative` gives it, for an alternative cost that changes the
    /// spell's text (cleave 702.148b, overload 702.96c).
    pub fn text_changed_version(
        &self,
        alternative: AlternativeCost,
    ) -> Option<(&ManaCost, &CardDefinition)> {
        self.abilities.iter().find_map(|a| match (a, alternative) {
            (Ability::Cleave { cost, cleaved }, AlternativeCost::Cleave) => {
                Some((cost, &**cleaved))
            }
            (Ability::Overload { cost, overloaded }, AlternativeCost::Overload) => {
                Some((cost, &**overloaded))
            }
            _ => None,
        })
    }
}

/// The alternative costs that change the spell's text (rule 612).
pub(crate) const TEXT_CHANGING: [AlternativeCost; 2] =
    [AlternativeCost::Cleave, AlternativeCost::Overload];

/// Rules 702.148a-b / 702.96a-c / 601.2b: cast for its cleave or overload
/// cost, the card has its changed text from now on (an illegal cast is
/// undone with everything else).
pub(crate) fn begin_casting(
    s: &mut GameState,
    card: ObjectId,
    payment: &crate::action::Payment,
) -> Result<(), InvalidAction> {
    let Some(alternative) = payment.alternative.filter(|a| TEXT_CHANGING.contains(a)) else {
        return Ok(());
    };
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    let own = obj
        .original_card
        .clone()
        .unwrap_or_else(|| obj.card.clone());
    let Some((_, changed)) = own.text_changed_version(alternative) else {
        let card = crate::i18n::Arg::name(&own.name);
        return Err(InvalidAction::InvalidChoice {
            reason: match alternative {
                AlternativeCost::Overload => crate::i18n::msg!("errors-no-overload", card = card),
                _ => crate::i18n::msg!("errors-no-cleave", card = card),
            },
        });
    };
    let changed = Arc::new(changed.clone());
    if let Some(o) = s.object_mut(card) {
        o.card = changed;
        o.original_card = Some(own);
    }
    Ok(())
}

/// Rules 702.148a / 702.96a: the cleave or overload cost replaces the mana
/// cost (118.9a); `card` is the spell being cast, its printed card its
/// `original_card`.
pub(crate) fn cost(
    s: &GameState,
    card: ObjectId,
    alternative: AlternativeCost,
) -> Result<(ManaCost, Vec<Cost>), InvalidAction> {
    let printed = s
        .object(card)
        .and_then(|o| o.original_card.clone().or_else(|| Some(o.card.clone())));
    printed
        .as_deref()
        .and_then(|c| {
            c.text_changed_version(alternative)
                .map(|(cost, _)| (cost.clone(), vec![]))
        })
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-not-keyword-alternative-cost"),
        })
}

/// Rules 702.148b / 702.96c: a card with its changed text keeps it as it's
/// cast (to the stack), and only there: `old` is the object moving to `to`.
pub(crate) fn keeps_characteristics(old: &GameObject, to: Zone) -> bool {
    to == Zone::Stack
        && old.original_card.as_ref().is_some_and(|own| {
            TEXT_CHANGING.iter().any(|alt| {
                own.text_changed_version(*alt)
                    .is_some_and(|(_, changed)| *changed == *old.card)
            })
        })
}
