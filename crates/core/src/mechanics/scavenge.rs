//! Scavenge (rule 702.97): "Scavenge [cost]" means "[Cost], Exile this
//! card from your graveyard: Put a number of +1/+1 counters equal to the
//! power of the card you exiled on target creature. Activate only as a
//! sorcery." (702.97a).
//!
//! A keyword that is an activated ability functioning while the card is in
//! a graveyard (`Ability::Scavenge`, whose form comes from
//! [`activated_form`] through the extension point
//! `mechanics::activated_form`), like embalm. The power is the exiled
//! card's as it last existed in the graveyard (it was exiled as a cost,
//! 608.2h). Granted with "the scavenge cost is equal to its mana cost" it's
//! `KeywordCost::ItsManaCost`; a card with no mana cost has an unpayable
//! cost (118.6).

use crate::ability::{Ability, ActivatedAbility, Cost, KeywordCost};
use crate::card::CardDefinition;
use crate::effect::{Amount, Effect, Objects, Quantity};
use crate::mana::ManaCost;
use crate::object::CounterKind;
use crate::target::TargetSpec;

impl Ability {
    /// Scavenge [cost] (rule 702.97a).
    pub fn scavenge(cost: &str) -> Ability {
        Ability::Scavenge(KeywordCost::Mana(
            ManaCost::parse(cost).expect("bad scavenge cost"),
        ))
    }

    /// "[It] has scavenge. The scavenge cost is equal to its mana cost"
    /// (rule 702.97a, as a granted ability).
    pub fn scavenge_equal_to_mana_cost() -> Ability {
        Ability::Scavenge(KeywordCost::ItsManaCost)
    }
}

/// Rule 702.97a: the activated ability scavenge stands for, on `card` (its
/// characteristics now, for a cost equal to its mana cost).
pub fn activated_form(ability: &Ability, card: &CardDefinition) -> Option<ActivatedAbility> {
    let Ability::Scavenge(cost) = ability else {
        return None;
    };
    // Rule 118.6: no mana cost, no payable scavenge cost.
    let mana = cost.for_card(card)?;
    Some(ActivatedAbility {
        text: Some(format!("Scavenge {mana}")),
        sorcery_speed: true,
        from_graveyard: true,
        ..ActivatedAbility::new(
            vec![Cost::Mana(mana), Cost::ExileThis],
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
    })
}
