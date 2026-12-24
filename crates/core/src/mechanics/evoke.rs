//! Evoke (rule 702.74): "Evoke [cost]" means "You may cast this card by
//! paying [cost] rather than paying its mana cost" and "When this permanent
//! enters, if its evoke cost was paid, its controller sacrifices it."
//!
//! - The alternative cost (118.9, chosen with `AlternativeCost::Evoke`):
//!   extension point `mechanics::alternative_cost` ([`cost`]). It may have
//!   parts that aren't mana ("Evoke—Exile a white card from your hand"),
//!   paid like any additional cost's.
//! - The triggered half is an ordinary triggered ability of the card, added
//!   with the keyword by [`CardDefinition::evoke`] and
//!   [`CardDefinition::evoke_with`], whose intervening "if" is `Condition::AlternativeCostPaid(AlternativeCost::Evoke)` (the
//!   permanent remembers the cost paid for the spell it was, 400.7d).

use crate::ability::{Ability, Cost, EvokeCost, Trigger};
use crate::action::AlternativeCost;
use crate::card::CardDefinition;
use crate::effect::{Condition, Effect, Objects};
use crate::error::InvalidAction;
use crate::mana::ManaCost;

impl CardDefinition {
    /// "Evoke [cost]" (rule 702.74a): the keyword and its "when this
    /// permanent enters, if its evoke cost was paid, its controller
    /// sacrifices it".
    pub fn evoke(self, cost: &str) -> CardDefinition {
        let [keyword, sacrifice] = Ability::evoke(cost);
        self.with_ability(keyword).with_ability(sacrifice)
    }

    /// "Evoke—[costs]" (rule 702.74a) with parts that aren't mana; no mana
    /// is "". `cost_text` is the cost as printed ("Exile a white card from
    /// your hand").
    pub fn evoke_with(self, mana: &str, additional: Vec<Cost>, cost_text: &str) -> CardDefinition {
        let [keyword, sacrifice] = evoked_for(mana, additional, &format!("Evoke—{cost_text}."));
        self.with_ability(keyword).with_ability(sacrifice)
    }
}

impl Ability {
    /// Evoke [cost] as the two abilities it means (rule 702.74a), for what
    /// gives it to other spells ("[spells] you cast gain evoke {4}").
    pub fn evoke(cost: &str) -> [Ability; 2] {
        evoked_for(cost, vec![], &format!("Evoke {cost}"))
    }
}

fn evoked_for(mana: &str, additional: Vec<Cost>, keyword: &str) -> [Ability; 2] {
    let cost = ManaCost::parse(mana).expect("bad evoke cost");
    let sacrifice = Ability::triggered_if(
            Trigger::this_enters(),
            Condition::AlternativeCostPaid(AlternativeCost::Evoke),
            vec![],
            Effect::its_controller_sacrifices(Objects::This),
        )
        .with_text(&format!(
            "{keyword} (When this permanent enters, if its evoke cost was paid, its controller sacrifices it.)"
        ));
    [Ability::Evoke(EvokeCost { cost, additional }), sacrifice]
}

/// Rule 702.74a: the evoke cost (the `instance`-th) replaces the mana cost (118.9a), with its
/// parts that aren't mana.
pub(crate) fn cost(
    abilities: &[Ability],
    instance: Option<usize>,
) -> Result<(ManaCost, Vec<Cost>), InvalidAction> {
    abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Evoke(e) => Some((e.cost.clone(), e.additional.clone())),
            _ => None,
        })
        .nth(instance.unwrap_or(0))
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-evoke"),
        })
}

/// An evoke cost, or the mana cost alone that states saved before it could
/// have other parts hold.
pub(crate) fn cost_or_saved_mana<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<EvokeCost, D::Error> {
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Cost(EvokeCost),
        Mana(ManaCost),
    }
    Ok(match serde::Deserialize::deserialize(d)? {
        Saved::Cost(cost) => cost,
        Saved::Mana(cost) => EvokeCost {
            cost,
            additional: vec![],
        },
    })
}
