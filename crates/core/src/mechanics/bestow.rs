//! Bestow (rule 702.103): "Bestow [cost]" means "As you cast this spell,
//! you may choose to cast it bestowed. If you do, you pay [cost] rather
//! than its mana cost" (702.103a).
//!
//! - The alternative cost (118.9, 601.2b / 601.2f-h, chosen with
//!   `AlternativeCost::Bestow`): extension point `mechanics::alternative_cost`
//!   ([`cost`]), with its parts that aren't mana; from the hand, or from
//!   the graveyard "using its bestow ability"
//!   (`Ability::CastFromGraveyardUsing`, 601.3). The mana value doesn't change (118.9c).
//! - The bestowed designation (`GameObject::bestowed`) is set as the spell
//!   is proposed ([`begin_casting`]), so from then on only its bestowed
//!   characteristics are evaluated to see whether it can be cast
//!   (702.103d: `cast_spell` reads [`bestowed`]): an Aura spell, not a
//!   creature spell, that targets a creature (702.103b, 303.4a, 601.2c).
//! - 702.103b: as a spell cast bestowed it becomes an Aura enchantment and
//!   gains enchant creature, and so does the permanent it becomes: an
//!   effect of the designation, applied in layers 4 and 6 (613.1d,
//!   613.1f: `layers`, [`apply_types`] and [`enchant`]); not a copiable
//!   value, so a permanent copying a bestowed Aura is the card's creature.
//!   The designation goes with the spell onto the battlefield (400.7d,
//!   `zones::move_object`) and with a copy of the spell (702.103c).
//! - 702.103e / 608.3b: a bestowed Aura spell whose target is illegal as it
//!   begins resolving ceases to be bestowed and resolves as a creature
//!   spell (`resolve`), rather than not resolving.
//! - 702.103f-g: a bestowed Aura that becomes unattached, or is attached
//!   illegally or phases in unattached, becomes unattached and ceases to be
//!   bestowed instead of going to the graveyard (an exception to 704.5m:
//!   `sba`, `zones::unattach`).
//! - A bestow card put onto the battlefield any other way than by being
//!   cast bestowed is an enchantment creature: the designation is set only
//!   by casting it so.

use crate::ability::{Ability, Cost};
use crate::action::{AlternativeCost, Payment};
use crate::card::{CardDefinition, CardType};
use crate::error::InvalidAction;
use crate::ids::ObjectId;
use crate::mana::ManaCost;
use crate::state::GameState;
use crate::target::ObjectFilter;

impl CardDefinition {
    /// "Bestow [cost]" (rule 702.103a).
    pub fn bestow(self, cost: &str) -> CardDefinition {
        self.bestow_with(cost, vec![])
    }

    /// "Bestow—[mana], [other costs]" (rule 702.103a): a bestow cost with
    /// parts that aren't mana ("Bestow—{R}, Collect evidence 6"), paid with
    /// it.
    pub fn bestow_with(self, cost: &str, additional: Vec<Cost>) -> CardDefinition {
        self.with_ability(Ability::Bestow {
            cost: ManaCost::parse(cost).expect("bad bestow cost"),
            additional,
        })
    }
}

impl Ability {
    /// "You may cast this card from your graveyard using its bestow
    /// ability" (rules 601.3, 702.103a).
    pub fn bestow_from_graveyard() -> Ability {
        Ability::CastFromGraveyardUsing(AlternativeCost::Bestow)
    }
}

/// Rule 702.103b: the enchant ability a bestowed Aura has: "enchant
/// creature".
pub(crate) fn enchant_filter() -> ObjectFilter {
    ObjectFilter::creature()
}

/// Rule 702.103b: the ability layer 6 gives a bestowed object.
pub(crate) fn enchant() -> Ability {
    Ability::Enchant(enchant_filter())
}

/// Rule 702.103b (layer 4, 613.1d; 205.1a): it becomes an Aura enchantment:
/// it isn't a creature, and with the creature type go its creature types;
/// it's an enchantment with the subtype Aura.
pub(crate) fn apply_types(card: &mut CardDefinition) {
    card.types.retain(|t| *t != CardType::Creature);
    if !card.types.contains(&CardType::Enchantment) {
        card.types.push(CardType::Enchantment);
    }
    card.all_creature_types = false;
    card.subtypes
        .retain(|t| crate::subtypes::creature_type_named(t).is_none());
    if !card.subtypes.iter().any(|t| t == "Aura") {
        card.subtypes.push("Aura".to_string());
    }
}

/// Rule 702.103d: the characteristics a spell being cast bestowed is
/// evaluated with: `card`, an Aura enchantment with enchant creature.
pub(crate) fn bestowed(card: &CardDefinition) -> CardDefinition {
    let mut card = card.clone();
    apply_types(&mut card);
    card.abilities.push(enchant());
    card
}

/// Rule 702.103a: the bestow cost among `abilities`, with its parts that
/// aren't mana.
pub(crate) fn cost(abilities: &[Ability]) -> Result<(ManaCost, Vec<Cost>), InvalidAction> {
    abilities
        .iter()
        .find_map(|a| match a {
            Ability::Bestow { cost, additional } => Some((cost.clone(), additional.clone())),
            _ => None,
        })
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-bestow"),
        })
}

/// Rules 702.103a / 702.103d / 601.2b: cast bestowed, the card being cast
/// is a bestowed Aura spell from the proposal on.
pub(crate) fn begin_casting(
    s: &mut GameState,
    card: ObjectId,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    if payment.alternative != Some(AlternativeCost::Bestow) {
        return Ok(());
    }
    if let Some(o) = s.object_mut(card) {
        o.bestowed = true;
    }
    Ok(())
}

/// Rule 702.103f: the bestowed Aura `id` ceases to be bestowed.
pub(crate) fn cease(s: &mut GameState, id: ObjectId) {
    if let Some(o) = s.object_mut(id)
        && o.bestowed
    {
        o.bestowed = false;
        let name = s.name_arg(id);
        s.log(crate::i18n::msg!("log-ceases-to-be-bestowed", card = name));
    }
}
