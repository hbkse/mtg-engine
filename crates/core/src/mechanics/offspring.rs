//! Offspring (rule 702.175): "Offspring [cost]" means "You may pay an
//! additional [cost] as you cast this spell" and "When this permanent
//! enters, if its offspring cost was paid, create a token that's a copy of
//! it, except it's 1/1" (702.175a).
//!
//! - The optional additional cost is modelled on kicker (702.33): the
//!   keyword is `Ability::Offspring`, chosen in the payment with
//!   `AdditionalCost::Offspring` (one per instance, 702.175b), its mana
//!   added to the total cost through the extension point
//!   `mechanics::optional_additional_costs` ([`add_costs`], 601.2f); which
//!   instances were paid is recorded on the spell and carried to the
//!   permanent (`CostsPaid::offspring`, through
//!   `mechanics::declared_costs`).
//! - [`CardDefinition::offspring`] adds the keyword and its triggered
//!   ability: `Condition::OffspringPaid` (each instance triggers on its own
//!   payment, 702.175b) and `Effect::CreateTokenCopies` of "it" with base
//!   power and toughness 1/1 (707.9b). If the permanent has left the
//!   battlefield, the copy uses its last known information (608.2h; 111.12
//!   doesn't apply). The token copies the keyword too, but its offspring
//!   cost wasn't paid, so its own ability doesn't trigger.

use crate::ability::{Ability, CopyExceptions, Trigger};
use crate::action::{AdditionalCost, Payment};
use crate::card::CardDefinition;
use crate::effect::{Amount, Condition, Effect, Objects};
use crate::error::InvalidAction;
use crate::ids::ObjectId;
use crate::mana::ManaCost;
use crate::state::GameState;

impl CardDefinition {
    /// "Offspring [cost]" (rule 702.175a): the keyword and its triggered
    /// ability; a second `offspring` is a second instance (702.175b).
    pub fn offspring(self, cost: &str) -> CardDefinition {
        let mana = ManaCost::parse(cost).expect("bad offspring cost");
        let instance = offspring_costs(&self.abilities).len();
        let enters = enters_ability(&mana, instance);
        self.with_ability(Ability::Offspring(mana))
            .with_ability(enters)
    }
}

/// Rule 702.175a: the triggered ability the `instance`-th offspring ability
/// of a card, or of a spell given one, stands for.
fn enters_ability(cost: &ManaCost, instance: usize) -> Ability {
    let reminder = format!(
        "Offspring {cost} (You may pay an additional {cost} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)"
    );
    Ability::triggered_if(
        Trigger::this_enters(),
        Condition::OffspringPaid(instance),
        vec![],
        Effect::CreateTokenCopies {
            of: Objects::This,
            count: Amount::Fixed(1),
            extra: vec![],
            extra_subtypes: vec![],
            player: None,
            except: CopyExceptions {
                power_toughness: Some((1, 1)),
                ..Default::default()
            },
            tapped: false,
            attached_to: None,
        },
    )
    .with_text(&reminder)
}

/// Rules 610.5 / 702.175a: what comes with `ability` as an effect gives it
/// to `spell`, as it's cast: gaining offspring is gaining its triggered
/// ability too, about its own cost (702.175b).
pub(crate) fn granted_with(s: &GameState, spell: ObjectId, ability: &Ability) -> Option<Ability> {
    let Ability::Offspring(cost) = ability else {
        return None;
    };
    let had = s.ability_list(spell);
    Some(enters_ability(cost, offspring_costs(&had).len()))
}

/// The offspring costs among `abilities`, in order (rule 702.175b).
fn offspring_costs(abilities: &[Ability]) -> Vec<&ManaCost> {
    abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Offspring(cost) => Some(cost),
            _ => None,
        })
        .collect()
}

/// Rules 702.175a-b / 601.2f: adds the mana of the offspring costs the
/// payment chooses to `total`; each instance may be paid once. `abilities`:
/// the spell's as it's cast (610.5).
pub(crate) fn add_costs(
    def: &CardDefinition,
    abilities: &[Ability],
    payment: &Payment,
    total: &mut ManaCost,
) -> Result<(), InvalidAction> {
    let costs = offspring_costs(abilities);
    let mut paid = 0u32;
    for index in paid_instances(payment) {
        let Some(mana) = costs.get(index) else {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-no-such-offspring",
                    card = crate::i18n::Arg::name(&def.name)
                ),
            });
        };
        if paid & (1 << index) != 0 {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-offspring-once"),
            });
        }
        total.symbols.extend(mana.symbols.iter().cloned());
        paid |= 1 << index;
    }
    Ok(())
}

/// The positions of the offspring abilities the payment pays.
fn paid_instances(payment: &Payment) -> impl Iterator<Item = usize> + '_ {
    payment.additional.iter().filter_map(|c| match c {
        AdditionalCost::Offspring(i) => Some(*i),
        _ => None,
    })
}

/// Rule 702.175b: which offspring costs the payment pays (checked by
/// [`add_costs`]), bit `i` for the `i`-th.
pub(crate) fn declared(payment: &Payment) -> u32 {
    paid_instances(payment)
        .filter(|i| *i < 32)
        .fold(0, |bits, i| bits | (1 << i))
}
