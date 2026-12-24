//! Cycling (rule 702.29): "Cycling [cost]" means "[Cost], Discard this
//! card: Draw a card", an activated ability that functions only from its
//! owner's hand; typecycling (702.29e) searches for a card of the type
//! instead. Its activated form comes from [`activated_form`] (extension
//! points `mechanics::activated_form` / `functions_only_from_hand`);
//! discarding a card this way is cycling it (702.29c, the `Cycled` event
//! fired by `engine::casting`).

use crate::ability::{Ability, ActivatedAbility, Cost};
use crate::card::{CardType, Supertype};
use crate::effect::{CardDestination, Effect};
use crate::mana::ManaCost;
use crate::target::{ObjectFilter, Predicate};

impl Ability {
    /// Cycling [cost] (rule 702.29a).
    pub fn cycling(cost: &str) -> Ability {
        Ability::Cycling {
            cost: ManaCost::parse(cost).expect("bad cycling cost"),
            typecycling: None,
            other: vec![],
            text: None,
        }
    }

    /// "Cycling—[costs]" (rule 702.29a) with a cost that isn't only mana
    /// ("Cycling—Pay 2 life."): `mana` (may be empty) and the other costs;
    /// `cost_text` is the cost as printed ("Pay 2 life").
    pub fn cycling_with(mana: &str, other: Vec<Cost>, cost_text: &str) -> Ability {
        Ability::Cycling {
            cost: ManaCost::parse(mana).expect("bad cycling cost"),
            typecycling: None,
            other,
            text: Some(format!("Cycling—{cost_text}")),
        }
    }

    /// [Subtype]cycling [cost] (rule 702.29e), e.g. swampcycling.
    pub fn typecycling(subtype: &str, cost: &str) -> Ability {
        Ability::Cycling {
            cost: ManaCost::parse(cost).expect("bad cycling cost"),
            typecycling: Some(subtype.to_string()),
            other: vec![],
            text: None,
        }
    }
}

/// Whether `ability` is a cycling ability.
pub(crate) fn is_cycling(ability: Option<&Ability>) -> bool {
    matches!(ability, Some(Ability::Cycling { .. }))
}

/// Rule 702.29a: cycling functions only while the card is in its owner's
/// hand.
pub(crate) fn functions_only_from_hand(ability: &Ability) -> bool {
    is_cycling(Some(ability))
}

/// Rule 702.29a: "Cycling [cost]" means "[Cost], Discard this card: Draw a
/// card"; 702.29e: typecycling searches for a card of the type, reveals
/// it, puts it into the hand and shuffles.
pub(crate) fn activated_form(ability: &Ability) -> Option<ActivatedAbility> {
    let Ability::Cycling {
        cost,
        typecycling,
        other,
        text: printed,
    } = ability
    else {
        return None;
    };
    let (text, effect) = match typecycling {
        None => (
            printed.clone().unwrap_or_else(|| format!("Cycling {cost}")),
            Effect::draw(1),
        ),
        Some(t) => (
            format!("{t}cycling {cost}"),
            Effect::search_library(typecycling_filter(t), 1, CardDestination::Hand),
        ),
    };
    // Rule 702.29a: the whole cost, mana (if any) and the rest, then
    // discarding the card.
    let mut costs = vec![];
    if !cost.symbols.is_empty() || other.is_empty() {
        costs.push(Cost::Mana(cost.clone()));
    }
    costs.extend(other.iter().cloned());
    costs.push(Cost::DiscardThis);
    Some(ActivatedAbility {
        text: Some(text),
        cycling: true,
        ..ActivatedAbility::new(costs, vec![], effect)
    })
}

/// Rule 702.29e: the card a typecycling ability searches for: usually a
/// subtype ("mountaincycling"), but any card type, subtype, supertype or
/// combination of them ("basic landcycling": a basic land card; "artifact
/// landcycling": a card that's both).
fn typecycling_filter(kind: &str) -> ObjectFilter {
    let mut filter = ObjectFilter::card_in_library();
    for word in kind.split_whitespace() {
        let supertype = match word.to_lowercase().as_str() {
            "basic" => Some(Supertype::Basic),
            "legendary" => Some(Supertype::Legendary),
            "snow" => Some(Supertype::Snow),
            _ => None,
        };
        let card_type = CardType::PERMANENT_TYPES
            .iter()
            .chain(&[CardType::Instant, CardType::Sorcery])
            .find(|t| format!("{t:?}").eq_ignore_ascii_case(word))
            .copied();
        filter = match (supertype, card_type) {
            (Some(st), _) => filter.supertype(st),
            (None, Some(t)) => filter.with(Predicate::Type(vec![t])),
            (None, None) => filter.subtype(word),
        };
    }
    filter
}
