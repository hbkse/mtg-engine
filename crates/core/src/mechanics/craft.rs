//! Craft (rule 702.167).
//!
//! Rule 702.167a: "Craft with [materials] [cost]" means "[Cost], Exile this
//! permanent, Exile [materials] from among permanents you control and/or
//! cards in your graveyard: Return this card to the battlefield transformed
//! under its owner's control. Activate only as a sorcery." A keyword that
//! is an activated ability (`Ability::Craft`, whose form comes from
//! [`activated_form`] through the extension point
//! `mechanics::activated_form`), built over existing costs and effects:
//! - the costs are the mana, `Cost::ExileThis` and `Cost::ExileAnyNumber`
//!   with the materials' filter (other than this permanent) and how many
//!   of them there are (`Together`), named in the payment
//!   (`AdditionalCost::Exile`, one each; the client is offered them as a
//!   `CostChoiceKind::ExileAny`); the cost exiles only permanents its
//!   activator controls and cards in their graveyard (118.3);
//! - rule 702.167b: materials described by a card type or subtype alone
//!   ("with artifact") are permanents of that type or cards of that type in
//!   a graveyard, so their filter is `ObjectFilter::in_zone(FilterZone::Any)`
//!   with that type;
//! - the effect records on "this card" (the card in exile, which the
//!   ability finds because the move paid its cost, 400.7j) the cards exiled
//!   for the cost (`Effect::UsedToCraft`), and returns it transformed under
//!   its owner's control (`Effect::PutOntoBattlefieldTransformedUnder`; rule
//!   712.11a: a card that isn't double-faced stays in exile). The permanent
//!   keeps them as it enters: rule 702.167c's "the exiled cards used to
//!   craft it", which its abilities find with
//!   `ObjectFilter::used_to_craft_it()`.
//!
//! While a player is activating a craft ability (paying its costs, rule
//! 602.2), a permanent moved from the battlefield records it on its zone
//! change (`GameEvent::ZoneChange::crafting`), for "when this creature is
//! exiled from the battlefield while you're activating a craft ability"
//! (`EventPredicate::WhileCrafting`).

use crate::ability::{Ability, ActivatedAbility, Cost, Trigger, Who};
use crate::effect::{Amount, Effect, Objects, PlayerRef};
use crate::event::{EventFilter, EventPredicate};
use crate::mana::ManaCost;
use crate::target::{FilterZone, ObjectFilter, Together};
use serde::{Deserialize, Serialize};

/// A craft ability's materials and cost (rule 702.167a).
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub struct Craft {
    /// The materials as printed ("artifact", "one or more Dinosaurs"), for
    /// the keyword's text.
    pub materials: String,
    /// What each material is (702.167b: a type alone is a permanent of that
    /// type or a card of that type in a graveyard).
    pub filter: ObjectFilter,
    /// What the materials are as a whole: how many ("with artifact" is
    /// exactly one, [`exactly`]; "with one or more" at least one,
    /// [`at_least`]) and anything else ("a Dinosaur, a Merfolk, a Pirate,
    /// and a Vampire": `Together::EachMatchesADifferent`).
    pub together: Vec<Together>,
    pub cost: ManaCost,
}

impl Craft {
    /// The keyword's text: "Craft with [materials] [cost]".
    pub fn text(&self) -> String {
        format!("Craft with {} {}", self.materials, self.cost)
    }
}

/// Exactly `n` materials ("with artifact", "with two creatures").
pub fn exactly(n: i32) -> Vec<Together> {
    vec![
        Together::AtLeast(Amount::Fixed(n)),
        Together::AtMost(Amount::Fixed(n)),
    ]
}

/// `n` or more materials ("with one or more Dinosaurs", "with four or more
/// nonlands with activated abilities").
pub fn at_least(n: i32) -> Vec<Together> {
    vec![Together::AtLeast(Amount::Fixed(n))]
}

impl Ability {
    /// Craft with [materials] [cost] (rule 702.167a): `materials` as
    /// printed, `filter` what each one is, `together` how many and what
    /// they are as a whole ([`exactly`], [`at_least`]).
    pub fn craft(
        materials: &str,
        filter: ObjectFilter,
        together: Vec<Together>,
        cost: &str,
    ) -> Ability {
        Ability::Craft(Box::new(Craft {
            materials: materials.to_string(),
            filter,
            together,
            cost: ManaCost::parse(cost).expect("bad craft cost"),
        }))
    }
}

impl Trigger {
    /// "When [what] is exiled from the battlefield while you're activating
    /// a craft ability" (rule 702.167a; a leaves-the-battlefield trigger,
    /// 603.10a).
    pub fn exiled_while_crafting(what: ObjectFilter) -> Trigger {
        Trigger::On(
            EventFilter::leaves_battlefield(what)
                .to(FilterZone::Exile)
                .with(EventPredicate::WhileCrafting(Who::You)),
        )
    }
}

/// Whether `ability` is a craft ability.
pub(crate) fn is_craft(ability: Option<&Ability>) -> bool {
    matches!(ability, Some(Ability::Craft(_)))
}

/// Rule 702.167a: the activated ability craft stands for.
pub fn activated_form(ability: &Ability) -> Option<ActivatedAbility> {
    let Ability::Craft(craft) = ability else {
        return None;
    };
    Some(ActivatedAbility {
        text: Some(craft.text()),
        sorcery_speed: true,
        ..ActivatedAbility::new(
            vec![
                Cost::Mana(craft.cost.clone()),
                Cost::ExileThis,
                // The materials are other than this permanent, which the
                // cost exiles on its own.
                Cost::ExileAnyNumber {
                    filter: craft.filter.clone().other(),
                    together: craft.together.clone(),
                },
            ],
            vec![],
            Effect::seq(vec![
                // Rule 702.167c: before it enters, so that what's chosen as
                // it enters can be about them.
                Effect::UsedToCraft {
                    materials: Objects::ExiledForCost,
                    crafted: Objects::This,
                },
                Effect::put_onto_battlefield_transformed(
                    Objects::This,
                    PlayerRef::OwnerOfThis,
                    None,
                ),
            ]),
        )
    })
}
