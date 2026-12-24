//! Eternalize (rule 702.129): "Eternalize [cost]" means "[Cost], Exile this
//! card from your graveyard: Create a token that's a copy of this card,
//! except it's black, it's 4/4, it has no mana cost, and it's a Zombie in
//! addition to its other types. Activate only as a sorcery." (702.129a). A
//! keyword that is an activated ability (`Ability::Eternalize`, whose form
//! comes from [`activated_form`] through the extension point
//! `mechanics::activated_form`), functioning from the graveyard (113.6b),
//! built like embalm (`mechanics::embalm`). A cost with parts that aren't
//! mana ("Eternalize—{2}{W}{W}, Discard a card") pays them with the mana.

use crate::ability::{Ability, ActivatedAbility, CopyExceptions, Cost, KeywordCost};
use crate::card::CardDefinition;
use crate::effect::{Amount, Effect, Objects};
use crate::mana::{Color, ManaCost};

impl Ability {
    /// Eternalize [cost] (rule 702.129a).
    pub fn eternalize(cost: &str) -> Ability {
        Ability::Eternalize {
            cost: KeywordCost::Mana(ManaCost::parse(cost).expect("bad eternalize cost")),
            other: vec![],
            text: None,
        }
    }

    /// "Eternalize—[mana], [other costs]" (rule 702.129a) with a cost that
    /// isn't only mana; `cost_text` is the whole cost as printed ("{2}{W}{W},
    /// Discard a card").
    pub fn eternalize_with(mana: &str, other: Vec<Cost>, cost_text: &str) -> Ability {
        Ability::Eternalize {
            cost: KeywordCost::Mana(ManaCost::parse(mana).expect("bad eternalize cost")),
            other,
            text: Some(format!("Eternalize—{cost_text}")),
        }
    }
}

/// Rule 702.129a: the activated ability eternalize stands for, on `card`.
pub fn activated_form(ability: &Ability, card: &CardDefinition) -> Option<ActivatedAbility> {
    let Ability::Eternalize { cost, other, text } = ability else {
        return None;
    };
    // Rule 118.6: no mana cost, no payable eternalize cost.
    let mana = cost.for_card(card)?;
    let text = text.clone().unwrap_or_else(|| format!("Eternalize {mana}"));
    let mut costs = vec![Cost::Mana(mana)];
    costs.extend(other.iter().cloned());
    costs.push(Cost::ExileThis);
    Some(ActivatedAbility {
        text: Some(text),
        sorcery_speed: true,
        from_graveyard: true,
        ..ActivatedAbility::new(
            costs,
            vec![],
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::This,
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                // Rule 707.9b: the exceptions are part of the copiable
                // values; 707.9d: a 4/4 copy loses a P/T-defining ability.
                except: CopyExceptions {
                    set_colors: Some(vec![Color::Black]),
                    power_toughness: Some((4, 4)),
                    no_mana_cost: true,
                    add_subtypes: vec!["Zombie".to_string()],
                    ..Default::default()
                },
                tapped: false,
            },
        )
    })
}
