//! Station (rule 702.184) and station cards (rule 722).
//!
//! Rule 702.184a: "Station" means "Tap another untapped creature you
//! control: Put a number of charge counters on this permanent equal to the
//! tapped creature's power. Activate only as a sorcery." It's a keyword
//! that is an activated ability (`Ability::Station`, whose form comes from
//! [`activated_form`] through the extension point
//! `mechanics::activated_form`): its cost is a "tap an untapped [filter]"
//! cost (`Cost::TapMatching`, the creature named in `AdditionalCost::Tap`),
//! and the tapped creature, as the object that paid the cost, is what the
//! effect counts (`Objects::LastSacrificed`), its power read as the ability
//! resolves (or as it last existed, 608.2h). Rule 702.184c: a static
//! ability may make a creature station using its toughness instead
//! (`StaticAbility::stations_using_toughness`, read by
//! `Quantity::StationAmount`).
//!
//! Rule 702.184b / 722.1: a card printed with station is a station card.
//! Rules 722.2 / 722.2a-b: each station symbol "{N+}" is a static ability:
//! as long as the permanent has N or more charge counters, it has the
//! abilities printed in its striation and, with a power/toughness box, is
//! a creature with that base power and toughness in addition to its other
//! types ([`CardDefinition::station_symbol`], a `StaticAbility::Conditional`
//! on the charge counters). The printed power and toughness belong to that
//! striation, so the card itself has none (`has_no_printed_pt`): 722.2c,
//! not in any zone other than the battlefield, nor on it below N. Rule
//! 722.4: the station ability itself and the abilities outside a
//! striation work at all times.

use crate::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use crate::card::{CardDefinition, CardType};
use crate::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects, Quantity};
use crate::object::CounterKind;
use crate::target::ObjectFilter;

impl Ability {
    /// Station (rule 702.184a).
    pub fn station() -> Ability {
        Ability::Station
    }
}

/// The charge counter (rule 702.184a).
pub fn charge() -> CounterKind {
    CounterKind::Named("charge".to_string())
}

/// Rule 702.184a: the activated ability "station" stands for.
pub fn activated_form(ability: &Ability) -> Option<ActivatedAbility> {
    if *ability != Ability::Station {
        return None;
    }
    Some(ActivatedAbility {
        text: Some("Station".to_string()),
        sorcery_speed: true,
        ..ActivatedAbility::new(
            vec![Cost::tap_matching(
                ObjectFilter::creature().you_control().other(),
                1,
            )],
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: charge(),
                count: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::StationAmount,
                },
            },
        )
    })
}

/// Rules 702.184b / 722.2: a station card's printed power and toughness
/// are part of its station symbol's static ability, not characteristics of
/// the card.
pub(crate) fn has_no_printed_pt(card: &CardDefinition) -> bool {
    card.abilities.contains(&Ability::Station)
}

impl CardDefinition {
    /// A station symbol "{N+}" and the abilities printed in its striation
    /// (rule 722.2a): "As long as this permanent has N or more charge
    /// counters on it, it has [abilities]". With `creature`, the striation
    /// also has the card's power/toughness box (722.2b): "... and is a
    /// creature with base power and toughness [P/T] in addition to its
    /// other types" (the P/T written on the card definition). A static
    /// ability in it applies as long as that holds; any other ability is
    /// granted to the permanent while it does.
    pub fn station_symbol(mut self, n: u32, abilities: Vec<Ability>, creature: bool) -> Self {
        let condition = || Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(charge()),
            },
            n: n as i32,
        };
        if creature {
            let pt = self
                .power
                .zip(self.toughness)
                .expect("a station creature has P/T");
            self = self.with_ability(Ability::as_long_as(
                condition(),
                StaticAbility::SetCharacteristics {
                    filter: ObjectFilter::attached_self(),
                    changes: CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        set_base_pt: Some(pt),
                        ..Default::default()
                    },
                },
            ));
        }
        for ability in abilities {
            let st = match ability {
                Ability::Static(st) => st,
                other => StaticAbility::GrantAbility {
                    filter: ObjectFilter::attached_self(),
                    ability: Box::new(other),
                },
            };
            self = self.with_ability(Ability::as_long_as(condition(), st));
        }
        self
    }
}
