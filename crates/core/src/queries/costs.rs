//! Costs and payments: the choices a cost asks the client for beyond mana
//! (rules 118.3, 601.2b, 602.2b), each with its candidates, answered with
//! entries in `Payment.additional`.

use super::describe::{
    HowMany, an_untapped_filter, describe_counted, describe_filter_a, describe_filter_plural,
    describe_qualities, describe_quality_a, describe_together, untapped_filter_plural,
};
use crate::ability::{Ability, Cost, TapCost};
use crate::action::AdditionalCost;
use crate::card::CardType;
use crate::effect::Amount;
use crate::engine::casting::objects_paid;
use crate::i18n::tr;
use crate::ids::{ObjectId, PlayerId};
use crate::object::CounterKind;
use crate::state::GameState;
use crate::target::{ObjectFilter, Predicate, SourceRelation, Together};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// What a `CostChoice` asks for; serialized as the variant name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum CostChoiceKind {
    /// One `AdditionalCost::Sacrifice`.
    Sacrifice,
    /// One `AdditionalCost::Discard`.
    Discard,
    /// One `AdditionalCost::Tap` with exactly `count` objects.
    Tap,
    /// Rule 107.3a: "tap X untapped [filter]": one `AdditionalCost::Tap`
    /// with exactly X of the candidates, X the value chosen for the
    /// ability (the client asks for X first, then `X` objects).
    TapX,
    /// Rules 107.3a / 701.9a: "discard X cards": X `AdditionalCost::Discard`s,
    /// each a different candidate (a card in hand), X the value chosen for
    /// the ability (the client asks for X first, then X cards).
    DiscardX,
    /// Rules 107.3a / 701.21a: "sacrifice X [filter]": X
    /// `AdditionalCost::Sacrifice`s, each a different candidate, X the
    /// value chosen for the spell or ability (the client asks for X first,
    /// then X permanents).
    SacrificeX,
    /// Rules 107.3a / 118.3: "exile X [cards] from your graveyard": X
    /// `AdditionalCost::Exile`s, each a different candidate, X the value
    /// chosen for the spell or ability (the client asks for X first, then
    /// X cards). Once X is given it's an `ExileAny` of exactly X.
    ExileX,
    /// Rules 107.3a / 118.3: "return X [filter] you control to their
    /// owner's hand": X `AdditionalCost::Return`s, each a different
    /// candidate, X the value chosen for the spell or ability (the client
    /// asks for X first, then X permanents).
    ReturnX,
    /// Rules 118.3 / 601.2b: "tap any number of untapped [filter]":
    /// optional; one `AdditionalCost::Tap` with any of the candidates.
    TapAny,
    /// "Tap an untapped [filter] or pay [mana]" (rule 118.8): one
    /// `AdditionalCost::Tap` naming one candidate, or nothing to pay
    /// `mana` instead.
    TapOrPay,
    /// Crew, saddle, or "tap any number of untapped [filter] with total
    /// power N or greater": one `AdditionalCost::Tap` whose candidates'
    /// `values` add up to at least `power`.
    Crew,
    /// A `Sacrifice`, or nothing to pay `mana` instead.
    SacrificeOrPay,
    /// Rule 701.4a: one `AdditionalCost::Behold` (a card in hand or a
    /// permanent you control), or nothing to pay `mana` instead.
    BeholdOrPay,
    /// One `AdditionalCost::Exile`.
    Exile,
    /// One `AdditionalCost::Reveal` (a card in hand).
    Reveal,
    /// Rule 702.51: optional; one `AdditionalCost::Convoke` with any of
    /// the candidates (each pays {1} or one mana of its color).
    Convoke,
    /// Rule 702.66: optional; one `AdditionalCost::Delve` with any of the
    /// candidates (each pays {1}).
    Delve,
    /// Rule 602.1e: optional; one `AdditionalCost::Tap` with any of the
    /// candidates (each pays {1} of an activation cost).
    TapForMana,
    /// "Exile N [cards] or pay [mana]" (rule 118.8): `count`
    /// `AdditionalCost::Exile`s, or none to pay `mana` instead.
    ExileOrPay,
    /// Rule 122.1: one `AdditionalCost::RemoveCountersOfKind` removing
    /// `count` counters in all from among `counters`; all from the same
    /// object with `one_object`.
    RemoveCounters,
    /// Rules 122.1 / 107.3a: "remove X [kind] counters from among
    /// [filter]": one `AdditionalCost::RemoveCountersOfKind` removing X
    /// counters in all from among `counters` (all from the same object with
    /// `one_object`), X the value chosen for the spell or ability (the
    /// client asks for X first).
    RemoveCountersX,
    /// Rule 702.153a: optional; an `AdditionalCost::Casualty` naming a
    /// creature you control with power `power` or greater, up to `count`
    /// of them (one per instance of casualty, 702.153b), or none.
    Casualty,
    /// Rule 702.126: optional; one `AdditionalCost::Improvise` with any of
    /// the candidates (artifacts; each pays {1}).
    Improvise,
    /// Rule 701.67: optional; one `AdditionalCost::Waterbend` with up to
    /// `count` of the candidates (artifacts and creatures; each pays {1}
    /// of the waterbend cost `mana`; `count` 0 when it has an X).
    Waterbend,
    /// Rule 702.194: optional; one `AdditionalCost::Teamwork` with
    /// candidates of total power `power` or more (declaring it casts the
    /// spell using teamwork), or none.
    Teamwork,
    /// "Discard a [filter] card or pay [mana]": one `AdditionalCost::Discard`,
    /// or nothing to pay `mana` instead.
    DiscardOrPay,
    /// "Discard a [filter] card or pay N life" (rules 701.9a, 119.4): one
    /// `AdditionalCost::Discard` naming a candidate, or
    /// `AdditionalCost::PayLife` to pay `life` life instead; one of the two.
    DiscardOrLife,
    /// "Sacrifice a [filter] or discard a [filter] card": one candidate, a
    /// `Discard` if it's among `discard`, else a `Sacrifice`.
    SacrificeOrDiscard,
    /// Rule 702.78a: optional; one `AdditionalCost::Conspire` naming
    /// `count` (two) of the candidates, or none.
    Conspire,
    /// Rule 701.4a: `count` `AdditionalCost::Behold`s, each a different
    /// card in hand or permanent you control ("behold N [quality] [and
    /// exile it]").
    Behold,
    /// Rule 701.68a: one `AdditionalCost::Blight`, a creature you control.
    Blight,
    /// Rule 701.68a: "blight N or pay [mana]": one `AdditionalCost::Blight`,
    /// or nothing to pay `mana` instead.
    BlightOrPay,
    /// One `AdditionalCost::Return`: a permanent you control returned to
    /// its owner's hand for an alternative cost (sneak's unblocked
    /// attacker, 702.190a) or an ability's cost (`Cost::ReturnMatching`).
    Return,
    /// Rules 118.3 / 602.2b: `count` `AdditionalCost::PutIntoGraveyard`s,
    /// each a different candidate ("put a card an opponent owns from exile
    /// into that player's graveyard", `Cost::PutIntoGraveyard`).
    PutIntoGraveyard,
    /// Rules 701.3d / 602.2b: one `AdditionalCost::Unattach` naming one of
    /// the candidates ("unattach an Equipment from this creature"). Not
    /// asked when there's only one.
    Unattach,
    /// Rules 601.2b / 118.8: one `AdditionalCost::Choose` naming one of the
    /// candidates ("choose a creature you control or ...").
    Choose,
    /// Rule 601.2b: one `AdditionalCost::CreatureType` naming a creature
    /// type (no candidates: the client asks for a name).
    CreatureType,
    /// Rules 118.3 / 602.2b: any number of `AdditionalCost::Exile`s among
    /// the candidates, meeting the description's requirement together
    /// ("exile any number of black cards ... with fifteen or more black
    /// mana symbols"), at least `count`. A craft ability's materials
    /// (rule 702.167a) are asked for this way. With a total mana value
    /// requirement ("with total mana value X"), `values` are the
    /// candidates' mana values and `mana_value` the total (X as announced).
    ExileAny,
    /// Rules 702.180a-b: optional; one `AdditionalCost::Harmonize` naming
    /// one of the candidates (an untapped creature you control, tapped to
    /// reduce the harmonize cost's generic mana by its power), or none.
    Harmonize,
    /// Rule 702.119a: one `AdditionalCost::Emerge` naming one of the
    /// candidates (a creature you control, sacrificed to reduce the emerge
    /// cost's generic mana by its mana value).
    Emerge,
    /// Rules 702.48a-b: optional; one `AdditionalCost::Offering` naming one
    /// of the candidates (a permanent sacrificed to reduce the total cost by
    /// its mana cost and cast the spell any time an instant could be), or
    /// none.
    Offering,
    /// Rules 701.21a / 118.3: "sacrifice one or more [filter]": at least
    /// `count` (and at most `max`, when set) `AdditionalCost::Sacrifice`s,
    /// each a different candidate (the source itself may be one).
    SacrificeAny,
    /// Rule 701.61a: forage: `count` (three) `AdditionalCost::Exile`s naming
    /// candidates among `exile` (cards in your graveyard), or one
    /// `AdditionalCost::Sacrifice` naming one of the other candidates (a
    /// Food you control); with `mana` ("forage or pay [mana]"), nothing
    /// named pays the mana instead.
    Forage,
    /// Rule 701.59a: "collect evidence N": one
    /// `AdditionalCost::CollectEvidence` naming different candidates (cards
    /// in your graveyard) whose mana values (`values`, in the same order)
    /// add up to `mana_value` (N) or more; any number of them. With no
    /// `mana_value`, N is computed from the spell's chosen targets ("the
    /// total mana value of the permanents this spell targets", described).
    CollectEvidence,
    /// Rules 118.8 / 601.2b: a cost with several options, one of which is
    /// paid: one `AdditionalCost::OneOf` naming the position of one of
    /// `options`, then that option's own choices answered as usual (none
    /// for "pay 4 life"; a mana option is paid with the rest of the mana).
    OneOf,
    /// Rules 602.2b / 701.26b: one `AdditionalCost::Untap` with exactly
    /// `count` of the candidates (tapped permanents you control).
    Untap,
}

/// One option of a cost with several (`CostChoiceKind::OneOf`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CostOption {
    /// The option in words ("Pay 4 life").
    pub description: String,
    /// The option as a choice to show ("Pay 4 life", "Sacrifice a
    /// creature").
    #[serde(default)]
    pub label: String,
    /// The choices paying this option asks for (as for that cost alone).
    pub choices: Vec<CostChoice>,
    /// For an option that is mana: the mana, paid with the spell's or
    /// ability's other mana.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mana: Option<String>,
}

/// A choice a non-mana cost asks for; the client answers it with entries in
/// `Payment.additional`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CostChoice {
    pub kind: CostChoiceKind,
    pub description: String,
    pub count: usize,
    pub power: Option<u32>,
    pub mana: Option<String>,
    /// May be left unpaid (choose none of the candidates): convoke, delve.
    pub optional: bool,
    pub candidates: Vec<ObjectId>,
    /// `RemoveCounters`: the counters that may be removed, as (object,
    /// kind, how many it has).
    pub counters: Vec<(ObjectId, CounterKind, u32)>,
    /// For `RemoveCounters` and `RemoveCountersX`: the counters named must
    /// all be on the same object ("remove two counters from a creature you
    /// control", not "from among creatures you control"). `counters` then
    /// lists only objects with enough of them, once the number is known.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub one_object: bool,
    /// For `SacrificeOrDiscard`: the candidates that are cards in hand,
    /// paid with `AdditionalCost::Discard` (the others with `Sacrifice`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub discard: Vec<ObjectId>,
    /// For `Forage`: the candidates that are cards in your graveyard,
    /// three of which are paid with `AdditionalCost::Exile` (the others are
    /// Foods, one paid with `AdditionalCost::Sacrifice`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exile: Vec<ObjectId>,
    /// For `Crew`: what each candidate (in the same order) counts for
    /// toward `power` — its power, or its toughness or more as a static
    /// ability says (rule 609.4, `StaticAbility::CountsForTapCosts`). For
    /// `CollectEvidence`, and `ExileAny` with a total mana value
    /// requirement: each candidate's mana value (rule 202.3). For
    /// `Casualty` with casualty X: each candidate's power (the most X it
    /// pays for).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<i32>,
    /// For `SacrificeAny` and `ExileAny`: the most candidates that may be
    /// named (`count` is the fewest); none means no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<usize>,
    /// Rule 107.3a: for a cost whose restriction names X ("sacrifice a
    /// creature you control with mana value X") listed before X is
    /// announced (`abilities` without `x`): the candidates are those that
    /// pay for some X, and this is the X each (in the same order) pays for,
    /// the smallest when several do; the client announces it as the
    /// ability's X. Empty once X is given (the candidates are then those for
    /// that X).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub x_values: Vec<u32>,
    /// Rule 601.2b: for a cost naming "that type" of a creature type chosen
    /// with the costs (`CreatureType`, Celestial Reunion's "choose a
    /// creature type and behold two creatures of that type"): the
    /// candidates for each type some candidate has (a changeling, 702.73a,
    /// is under every key). `candidates` is every one of any type.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub by_creature_type: BTreeMap<String, Vec<ObjectId>>,
    /// For `CreatureType` (rules 601.2b, 205.3m): the types there are to
    /// choose from, those of what the player sees in the game first. Where another cost's `by_creature_type` lists some, only
    /// those can pay that one too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub creature_types: Vec<String>,
    /// For `CollectEvidence` (rule 701.59a): the total mana value N the
    /// named candidates must reach. For `ExileAny` with a total mana value
    /// requirement, that total (202.3; "with total mana value X": exactly
    /// the X announced, given once `x` is).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mana_value: Option<u32>,
    /// For `DiscardOrLife`: the life paid instead of discarding (rule 119.4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub life: Option<u32>,
    /// For `OneOf`: the options, in order (`AdditionalCost::OneOf` names
    /// one by its position).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<CostOption>,
    /// What it asks, for a prompt: `description` capitalized ("Sacrifice a
    /// creature").
    #[serde(default)]
    pub prompt: String,
    /// The answer once the objects are picked, for a button a client adds
    /// a count to: "Crew", "Saddle", "Teamwork", "Sacrifice", "Exile",
    /// "Collect evidence", "Tap", "Done"; `None` when picking the last
    /// object answers it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_label: Option<String>,
    /// The answer that picks nothing, when there is one: "Pay {1} instead"
    /// ("or pay"), "Pay with mana" (convoke, delve, improvise, ...),
    /// "Don't sacrifice" (casualty), "Don't tap a creature" (harmonize),
    /// "Don't use teamwork", "Pay 3 life instead", "Don't conspire".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip_label: Option<String>,
    /// For `RemoveCounters`: each of `counters` in words ("+1/+1 counter
    /// from Name").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub counter_labels: Vec<String>,
    /// Rules 118.3 / 602.2b: the candidates that can't be named beside this
    /// one, whatever else is ("two cards with the same name": those with
    /// another name), for each candidate that rules some out.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub not_beside: BTreeMap<ObjectId, Vec<ObjectId>>,
    /// Rules 118.3 / 602.2b: what the candidates named must meet together,
    /// and the object whose cost asks it (`first_payment`; the description
    /// says it to a client).
    #[serde(skip)]
    #[schemars(skip)]
    pub(crate) together: Option<(ObjectId, Vec<Together>)>,
}

impl CostChoice {
    /// Whether it must be paid and there aren't objects enough to pay it.
    pub(crate) fn too_few(&self) -> bool {
        use CostChoiceKind as K;
        if self.optional || self.mana.is_some() || self.life.is_some() {
            return false;
        }
        // What adds up to a number: the most they come to.
        let sum = |least: Option<u32>| {
            let most: i64 = self.values.iter().map(|v| i64::from((*v).max(0))).sum();
            least.is_some_and(|least| most < i64::from(least))
        };
        match self.kind {
            K::OneOf => self
                .options
                .iter()
                .all(|o| o.choices.iter().any(CostChoice::too_few)),
            K::CreatureType => false,
            K::RemoveCounters => {
                let there: usize = self.counters.iter().map(|(_, _, n)| *n as usize).sum();
                there < self.count
            }
            K::Crew => sum(self.power),
            K::CollectEvidence => sum(self.mana_value),
            _ => self.candidates.len() < self.count || (self.count > 0 && sum(self.mana_value)),
        }
    }

    /// Keeps only these candidates, each with its value.
    pub(crate) fn keep(&mut self, kept: impl Fn(ObjectId) -> bool) {
        if !self.values.is_empty() {
            let worth = self.candidates.iter().zip(&self.values);
            let values = worth.filter(|(c, _)| kept(**c)).map(|(_, value)| *value);
            self.values = values.collect();
        }
        self.candidates.retain(|c| kept(*c));
    }

    /// A choice of `kind`, described as `description`, asking for nothing
    /// yet (count 0, no candidates, required).
    pub(crate) fn new(kind: CostChoiceKind, description: impl Into<String>) -> CostChoice {
        CostChoice {
            kind,
            description: description.into(),
            count: 0,
            power: None,
            mana: None,
            optional: false,
            candidates: vec![],
            counters: vec![],
            one_object: false,
            discard: vec![],
            exile: vec![],
            values: vec![],
            max: None,
            x_values: vec![],
            by_creature_type: BTreeMap::new(),
            creature_types: vec![],
            mana_value: None,
            life: None,
            options: vec![],
            prompt: String::new(),
            done_label: None,
            skip_label: None,
            counter_labels: vec![],
            not_beside: BTreeMap::new(),
            together: None,
        }
    }

    /// Fills its labels (`prompt`, `done_label`, `skip_label`,
    /// `counter_labels`) from the rest.
    pub(crate) fn labelled(mut self, state: &GameState) -> CostChoice {
        use CostChoiceKind as K;
        self.prompt = super::describe::capitalized(&self.description);
        let pay_instead = |mana: &Option<String>| {
            mana.as_ref()
                .map(|m| tr!("cost-choice-pay-instead", mana = m))
        };
        let (done, skip): (Option<String>, Option<String>) = match self.kind {
            // Rules 702.122a / 702.171a: crew, or saddle (its done label set
            // as it's listed).
            K::Crew => (
                Some(
                    self.done_label
                        .clone()
                        .unwrap_or_else(|| tr!("cost-choice-done-crew")),
                ),
                None,
            ),
            // Rule 702.194a.
            K::Teamwork => (
                Some(tr!("cost-choice-done-teamwork")),
                self.optional.then(|| tr!("cost-choice-skip-teamwork")),
            ),
            // Rules 701.21a / 118.3.
            K::SacrificeAny => (Some(tr!("cost-choice-done-sacrifice")), None),
            K::ExileAny => (
                Some(tr!("cost-choice-done-exile")),
                self.optional.then(|| tr!("cost-choice-skip-exile")),
            ),
            // Rules 118.3 / 601.2b: any number, none included.
            K::TapAny => (
                Some(tr!("cost-choice-done-tap")),
                Some(tr!("cost-choice-skip-tap")),
            ),
            // Rule 118.8: "tap ... or pay [mana]".
            K::TapOrPay => (Some(tr!("cost-choice-done-tap")), pay_instead(&self.mana)),
            // Rule 701.59a.
            K::CollectEvidence => (Some(tr!("cost-choice-done-collect-evidence")), None),
            // Rule 702.78a.
            K::Conspire => (
                Some(tr!("cost-choice-done-tap")),
                Some(tr!("cost-choice-skip-conspire")),
            ),
            // Rule 702.153a.
            K::Casualty => (
                Some(tr!("cost-choice-done")),
                Some(tr!("cost-choice-skip-casualty")),
            ),
            // Rule 702.180a.
            K::Harmonize => (None, Some(tr!("cost-choice-skip-harmonize"))),
            // Rule 702.119a: required with the emerge cost.
            K::Emerge => (None, None),
            // Rule 702.48a: optional.
            K::Offering => (None, Some(tr!("cost-choice-skip-offering"))),
            // Rule 701.61a: "forage or pay".
            K::Forage => (None, pay_instead(&self.mana)),
            K::SacrificeOrPay
            | K::BeholdOrPay
            | K::ExileOrPay
            | K::BlightOrPay
            | K::DiscardOrPay => (None, pay_instead(&self.mana)),
            // Rule 119.4.
            K::DiscardOrLife => (
                None,
                Some(tr!(
                    "cost-choice-pay-life-instead",
                    life = self.life.unwrap_or(0)
                )),
            ),
            // Rules 702.51a / 702.66a / 702.126a / 701.67a: any number, or mana.
            K::Convoke | K::Delve | K::TapForMana | K::Improvise | K::Waterbend => (
                Some(tr!("cost-choice-done")),
                Some(tr!("cost-choice-pay-with-mana")),
            ),
            K::Sacrifice
            | K::Discard
            | K::Tap
            | K::TapX
            | K::DiscardX
            | K::SacrificeX
            | K::ExileX
            | K::ReturnX
            | K::Exile
            | K::Reveal
            | K::RemoveCounters
            | K::RemoveCountersX
            | K::SacrificeOrDiscard
            | K::Behold
            | K::Blight
            | K::Return
            | K::PutIntoGraveyard
            | K::Unattach
            | K::Choose
            | K::CreatureType
            // Rules 602.2b / 701.26b: like a tap cost.
            | K::Untap
            // Rule 118.8: an option is picked (its `label`), then its
            // own choices.
            | K::OneOf => (None, None),
        };
        for option in &mut self.options {
            option.label = super::describe::capitalized(&option.description);
            option.choices = std::mem::take(&mut option.choices)
                .into_iter()
                .map(|c| c.labelled(state))
                .collect();
        }
        self.done_label = done;
        self.skip_label = skip;
        self.counter_labels = self
            .counters
            .iter()
            .map(|(id, kind, _)| {
                tr!(
                    "cost-choice-counter-from",
                    counter = super::describe::counter_name(kind),
                    name = super::object_name(state, *id)
                )
            })
            .collect();
        self
    }

    pub(crate) fn count(mut self, count: usize) -> CostChoice {
        self.count = count;
        self
    }

    pub(crate) fn candidates(mut self, candidates: Vec<ObjectId>) -> CostChoice {
        self.candidates = candidates;
        self
    }

    pub(crate) fn together(mut self, source: ObjectId, together: &[Together]) -> CostChoice {
        // (How many is in `count` and `max`.)
        let number = |t: &Together| {
            matches!(
                t,
                Together::AtLeast(Amount::Fixed(_)) | Together::AtMost(Amount::Fixed(_))
            )
        };
        let asked: Vec<Together> = together.iter().filter(|t| !number(t)).cloned().collect();
        self.together = (!asked.is_empty()).then_some((source, asked));
        self
    }

    /// Fills `not_beside`, and leaves out the candidates too few others go
    /// beside.
    fn apart(mut self, state: &GameState, player: PlayerId) -> CostChoice {
        let Some((source, together)) = &self.together else {
            return self;
        };
        let asked: Vec<&Together> = together.iter().filter(|t| t.broken_for_good()).collect();
        if asked.is_empty() {
            return self;
        }
        let _layers = state.layer_session();
        let ctx = crate::state::ResolutionContext::new(player, *source);
        let fit = |set: &[ObjectId]| {
            let holds = |t: &&Together| crate::engine::targets::together_holds(state, t, set, &ctx);
            asked.iter().all(holds)
        };
        let there: Vec<ObjectId> = self
            .candidates
            .iter()
            .copied()
            .filter(|c| fit(&[*c]))
            .collect();
        let mut not_beside = BTreeMap::new();
        for a in &there {
            let others = there.iter().copied().filter(|b| b != a);
            let apart: Vec<ObjectId> = others.filter(|b| !fit(&[*a, *b])).collect();
            if !apart.is_empty() {
                not_beside.insert(*a, apart);
            }
        }
        let beside = |c: ObjectId| there.len() - not_beside.get(&c).map_or(0, Vec::len);
        let enough = self.count;
        let kept: Vec<ObjectId> = there
            .iter()
            .copied()
            .filter(|c| beside(*c) >= enough)
            .collect();
        self.keep(|c| kept.contains(&c));
        not_beside.retain(|c, apart| {
            apart.retain(|o| kept.contains(o));
            kept.contains(c) && !apart.is_empty()
        });
        self.not_beside = not_beside;
        self
    }

    pub(crate) fn mana(mut self, mana: impl ToString) -> CostChoice {
        self.mana = Some(mana.to_string());
        self
    }

    pub(crate) fn power(mut self, power: u32) -> CostChoice {
        self.power = Some(power);
        self
    }

    pub(crate) fn optional(mut self, optional: bool) -> CostChoice {
        self.optional = optional;
        self
    }

    /// For `ExileAny` with a total mana value requirement ("with total
    /// mana value X", rule 202.3): each candidate's mana value in `values`,
    /// and the total in `mana_value` once it's known (exactly it when
    /// `TotalManaValueAtMost` names the same; at least it otherwise).
    fn exile_mana_values(mut self, state: &GameState, together: &[Together]) -> CostChoice {
        let total = together.iter().find_map(|t| match t {
            Together::TotalManaValueAtLeast(a) => Some(a),
            _ => None,
        });
        let Some(total) = total else {
            return self;
        };
        self.values = self
            .candidates
            .iter()
            .map(|id| {
                state
                    .characteristics_arc(*id)
                    .map_or(0, |c| c.mana_value() as i32)
            })
            .collect();
        if let Amount::Fixed(n) = total {
            self.mana_value = Some((*n).max(0) as u32);
        }
        self
    }
}

/// Rules 118.3 / 602.2b: how an "exile any number of [objects] [with ...]"
/// cost reads ("exile 1 or more [artifacts] with total mana value X", craft's
/// "exile 1 [artifact]", 702.167a), with the fewest and the most objects it
/// names (`Together::AtLeast` / `Together::AtMost`, as computed now).
fn exile_any_description(
    filter: &ObjectFilter,
    together: &[Together],
) -> (String, usize, Option<usize>) {
    let min = together
        .iter()
        .filter_map(|t| match t {
            Together::AtLeast(Amount::Fixed(n)) => Some((*n).max(0) as usize),
            _ => None,
        })
        .max()
        .unwrap_or(0);
    let max = together
        .iter()
        .filter_map(|t| match t {
            Together::AtMost(Amount::Fixed(n)) => Some((*n).max(0) as usize),
            _ => None,
        })
        .min();
    // Rule 202.3: "with total mana value N" is both bounds of the sum.
    let at_least = together.iter().find_map(|t| match t {
        Together::TotalManaValueAtLeast(a) => Some(a),
        _ => None,
    });
    let at_most = together.iter().find_map(|t| match t {
        Together::TotalManaValueAtMost(a) => Some(a),
        _ => None,
    });
    let exact = match (at_least, at_most) {
        (Some(a), Some(b)) if a == b => Some(match a {
            Amount::Fixed(n) => n.to_string(),
            _ => "X".into(),
        }),
        _ => None,
    };
    // "1 or more other artifacts", not "1 or more another artifact"; "any
    // number of white cards in your hand".
    let plural = describe_filter_plural(filter);
    let mut description = match max {
        Some(m) if m == min && min == 1 => {
            tr!("cost-choice-exile", what = describe_filter_a(filter))
        }
        Some(m) if m == min && min > 0 => {
            tr!("cost-choice-exile-exactly", count = min, what = plural)
        }
        _ if min > 0 => tr!("cost-choice-exile-at-least", count = min, what = plural),
        Some(m) => tr!("cost-choice-exile-up-to", count = m, what = plural),
        None => tr!("cost-choice-exile-any-number", what = plural),
    };
    for t in together
        .iter()
        .filter(|t| !matches!(t, Together::AtLeast(_) | Together::AtMost(_)))
        .filter(|t| {
            exact.is_none()
                || !matches!(
                    t,
                    Together::TotalManaValueAtLeast(_) | Together::TotalManaValueAtMost(_)
                )
        })
    {
        description = with_condition(description, describe_together(t));
    }
    if let Some(n) = exact {
        description = tr!(
            "cost-choice-with-total-mana-value",
            cost = description,
            value = n
        );
    }
    (description, min, max)
}

/// Rule 107.3a: "exile X [cards]": exactly X, no value announced yet.
fn is_exactly_x(together: &[Together]) -> bool {
    together.contains(&Together::AtLeast(Amount::X))
        && together.contains(&Together::AtMost(Amount::X))
}

/// "A Swamp and a Forest" (rule 118.3): what a cost takes when it's one of
/// each of these descriptions, no fewer and no more.
fn one_of_each(t: &Together, min: usize, max: Option<usize>) -> Option<String> {
    let Together::EachMatchesADifferent(filters) = t else {
        return None;
    };
    // Only what's yours can be sacrificed (701.21a).
    let yours = Predicate::Controller(crate::target::ControllerFilter::You);
    let words = filters
        .iter()
        .map(|f| describe_filter_a(&f.clone().without(&yours)));
    (min == filters.len() && max == Some(min))
        .then(|| super::describe::and_list(&words.collect::<Vec<_>>()))
}

/// A cost in words with a requirement of what it names together.
fn with_condition(cost: String, condition: String) -> String {
    tr!(
        "cost-choice-with-condition",
        cost = cost,
        condition = condition
    )
}

/// The choices `costs` ask `player` for, paying for `source`, X not
/// announced yet (see [`cost_choices_with_x`]).
pub fn cost_choices(
    state: &GameState,
    player: PlayerId,
    source: ObjectId,
    costs: &[Cost],
) -> Vec<CostChoice> {
    cost_choices_with_x(state, player, source, costs, None)
}

/// The largest X tried for a cost naming X listed before X is announced
/// (a mana value, power or toughness above it is very rare).
const MAX_LISTED_X: u32 = 20;

/// The choices `costs` ask for, with X announced as `x` (rules 107.3a /
/// 602.2b: a cost naming X, "sacrifice a creature you control with mana
/// value X", is paid with that value). With no `x`, such a cost lists every
/// candidate that pays for some X, each with that X (`x_values`), so the
/// client can take X from the chosen one.
pub fn cost_choices_with_x(
    state: &GameState,
    player: PlayerId,
    source: ObjectId,
    costs: &[Cost],
    x: Option<u32>,
) -> Vec<CostChoice> {
    let _layers = state.layer_session();
    let fixed = |x: u32| -> Vec<Cost> {
        costs
            .iter()
            .cloned()
            .map(|mut c| {
                c.fix_x(x);
                c
            })
            .collect()
    };
    if let Some(x) = x {
        return listed_cost_choices(state, player, source, &fixed(x))
            .into_iter()
            // Rule 107.3a: with X 0, "reveal X cards" reveals none.
            .filter(|(c, _)| c.count > 0 || c.kind != CostChoiceKind::Reveal)
            .map(|(c, _)| c.apart(state, player).labelled(state))
            .collect();
    }
    let mut out = listed_cost_choices(state, player, source, costs);
    if out.iter().any(|(_, names_x)| *names_x) {
        for (choice, names_x) in &mut out {
            if *names_x {
                choice.candidates.clear();
            }
        }
        // Each choice lists the same costs in the same order, whatever X.
        for x in 0..=MAX_LISTED_X {
            let at_x = listed_cost_choices(state, player, source, &fixed(x));
            for ((choice, names_x), (with_x, _)) in out.iter_mut().zip(at_x) {
                if !*names_x {
                    continue;
                }
                for id in with_x.candidates {
                    if !choice.candidates.contains(&id) {
                        choice.candidates.push(id);
                        choice.x_values.push(x);
                    }
                }
            }
        }
    }
    out.into_iter()
        .map(|(c, _)| c.apart(state, player).labelled(state))
        .collect()
}

/// Rule 205.3m: the creature types `player` may choose from, those of what
/// they see on the battlefield, in graveyards and in their hand first.
fn creature_types_to_choose(state: &GameState, player: PlayerId) -> Vec<String> {
    let there: BTreeSet<String> = state
        .permanents()
        .map(|o| o.id)
        .chain(
            state
                .players
                .iter()
                .flat_map(|p| p.graveyard.iter().copied()),
        )
        .chain(state.player(player).hand.iter().copied())
        .filter_map(|o| state.characteristics_arc(o))
        .flat_map(|c| c.subtypes.clone())
        .collect();
    let mut types: Vec<String> = crate::subtypes::CREATURE_TYPES
        .iter()
        .map(|t| t.to_string())
        .collect();
    types.sort_by_cached_key(|t| (!there.contains(t), t.clone()));
    types
}

/// The choices `costs` ask for as they read now, each with whether its
/// cost names X.
fn listed_cost_choices(
    state: &GameState,
    player: PlayerId,
    source: ObjectId,
    costs: &[Cost],
) -> Vec<(CostChoice, bool)> {
    let mine_on_battlefield = |ids: Vec<ObjectId>, untapped: bool| -> Vec<ObjectId> {
        ids.into_iter()
            .filter(|id| {
                state.object(*id).is_some_and(|o| {
                    o.is_on_battlefield() && o.controller == player && !(untapped && o.tapped)
                })
            })
            .collect()
    };
    let matching = |f: &ObjectFilter| state.objects_matching(f, player, Some(source));
    let not_source = |ids: Vec<ObjectId>| -> Vec<ObjectId> {
        ids.into_iter().filter(|id| *id != source).collect()
    };
    // Rules 118.3 / 602.2b: what an exile cost may take, as paying checks
    // it (`exilable_for_cost`: a permanent you control, a card in a
    // graveyard the filter allows, ...).
    let exilable = |f: &ObjectFilter| -> Vec<ObjectId> {
        not_source(matching(f))
            .into_iter()
            .filter(|id| crate::engine::costs::exilable_for_cost(state, player, f, *id, source))
            .collect()
    };
    let in_hand = |ids: Vec<ObjectId>| -> Vec<ObjectId> {
        ids.into_iter()
            .filter(|id| *id != source && state.player(player).hand.contains(id))
            .collect()
    };
    // A card in hand or a permanent you control (rule 701.4a: what may be
    // beheld).
    let beholdable = |ids: Vec<ObjectId>| -> Vec<ObjectId> {
        ids.into_iter()
            .filter(|id| {
                *id != source
                    && (state.player(player).hand.contains(id)
                        || state
                            .object(*id)
                            .is_some_and(|o| o.is_on_battlefield() && o.controller == player))
            })
            .collect()
    };
    use CostChoiceKind as K;
    let mut out = vec![];
    // Rule 601.2b: a type chosen with the cost isn't known yet, so the
    // candidates of the costs that depend on it are every object of any
    // type (the engine checks the choice).
    let type_chosen_with_cost = costs.iter().any(|c| matches!(c, Cost::ChooseCreatureType));
    let chosen_type = Predicate::Source(SourceRelation::ChosenType);
    for original in costs {
        let unchosen;
        let cost = match original {
            Cost::Behold {
                filter,
                count,
                exile,
            } if type_chosen_with_cost => {
                unchosen = Cost::Behold {
                    filter: filter.clone().without(&chosen_type),
                    count: *count,
                    exile: *exile,
                };
                &unchosen
            }
            other => other,
        };
        let choice = match cost {
            // Rules 601.2b / 118.8: "choose [filter]".
            Cost::ChooseObject(f) => CostChoice::new(K::Choose, tr!("cost-choice-choose", what = describe_filter_a(f)))
                .count(1)
                .candidates(not_source(matching(f))),
            // Rules 107.3a / 118.3: "exile X [cards]", X not announced yet.
            Cost::ExileAnyNumber { filter, together } if is_exactly_x(together) => {
                CostChoice::new(
                    K::ExileX,
                    tr!("cost-choice-exile-x", what = super::describe::describe_filter_plural(filter)),
                )
                .candidates(exilable(filter))
            }
            // Rules 118.3 / 602.2b: "exile any number of [cards] [with ...]".
            Cost::ExileAnyNumber { filter, together } => {
                let (description, min, max) = exile_any_description(filter, together);
                let mut choice = CostChoice::new(K::ExileAny, description)
                    // "Exile N cards" (`Cost::exile_cards`): at least N.
                    .count(min)
                    .optional(min == 0)
                    // Permanents you control and cards in your graveyard (118.3).
                    .candidates(exilable(filter))
                    .together(source, together)
                    .exile_mana_values(state, together);
                choice.max = max;
                choice
            }
            // Rule 601.2b: "choose a creature type".
            Cost::ChooseCreatureType => {
                let mut choice = CostChoice::new(K::CreatureType, tr!("cost-choice-choose-creature-type"));
                choice.creature_types = creature_types_to_choose(state, player);
                choice
            }
            Cost::SacrificeMatching(f) => {
                CostChoice::new(K::Sacrifice, tr!("cost-choice-sacrifice", what = describe_filter_a(f)))
                    .count(1)
                    .candidates(mine_on_battlefield(matching(f), false))
            }
            // Rules 701.21a / 118.3: "sacrifice one or more [filter]" (at
            // most N: "sacrifice N [filter] with different names").
            Cost::SacrificeAnyNumber {
                filter,
                min,
                together,
            } => {
                // Rule 601.2f: a computed number, as it is now.
                let number = |a: &Amount| {
                    let ctx = crate::state::ResolutionContext::new(player, source);
                    crate::engine::resolve::amount(state, &ctx, a).max(0) as usize
                };
                let min = number(min);
                let max = together
                    .iter()
                    .filter_map(|t| match t {
                        Together::AtMost(n) => Some(number(n)),
                        _ => None,
                    })
                    .min();
                let each = together.iter().find_map(|t| one_of_each(t, min, max));
                let mut description = if let Some(what) = &each {
                    tr!("cost-choice-sacrifice", what = what.clone())
                } else if max == Some(min) && min == 1 {
                    tr!("cost-choice-sacrifice", what = describe_filter_a(filter))
                } else if max == Some(min) {
                    tr!(
                        "cost-choice-sacrifice-exactly",
                        count = min,
                        what = describe_filter_plural(filter)
                    )
                } else {
                    tr!(
                        "cost-choice-sacrifice-at-least",
                        count = min,
                        what = describe_filter_plural(filter)
                    )
                };
                let told = |t: &&Together| match t {
                    Together::AtMost(_) => true,
                    Together::EachMatchesADifferent(_) => each.is_some(),
                    _ => false,
                };
                for t in together.iter().filter(|t| !told(t)) {
                    description = with_condition(description, describe_together(t));
                }
                let mut choice = CostChoice::new(K::SacrificeAny, description)
                .count(min)
                .optional(min == 0)
                .candidates(mine_on_battlefield(matching(filter), false))
                .together(source, together);
                choice.max = max;
                choice
            }
            Cost::SacrificeOrPay { filter, mana } => CostChoice::new(
                K::SacrificeOrPay,
                tr!("cost-choice-sacrifice-or-pay", what = describe_filter_a(filter), mana = mana.to_string()),
            )
            .count(1)
            .mana(mana)
            .candidates(mine_on_battlefield(matching(filter), false)),
            Cost::BeholdOrPay { filter, mana } => CostChoice::new(
                K::BeholdOrPay,
                tr!("cost-choice-behold-or-pay", what = describe_quality_a(filter), mana = mana.to_string()),
            )
            .count(1)
            .mana(mana)
            .candidates(beholdable(matching(filter))),
            Cost::DiscardCard => CostChoice::new(K::Discard, tr!("cost-choice-discard-a-card"))
                .count(1)
                .candidates(not_source(state.player(player).hand.clone())),
            // Rules 107.3a / 701.9a: "discard X cards".
            Cost::DiscardX => CostChoice::new(K::DiscardX, tr!("cost-choice-discard-x"))
                .candidates(not_source(state.player(player).hand.clone())),
            Cost::DiscardXMatching(f) => CostChoice::new(
                K::DiscardX,
                tr!("cost-choice-discard-x-matching", what = super::describe::describe_discarded(f, true)),
            )
            .candidates(in_hand(matching(f))),
            // Rules 107.3a / 118.3: "return X [filter] you control".
            Cost::ReturnX(f) => CostChoice::new(
                K::ReturnX,
                tr!(
                    "cost-choice-return-x",
                    what = super::describe::describe_filter_plural(&f.clone().you_control())
                ),
            )
            .candidates(mine_on_battlefield(matching(f), false)),
            // Rules 107.3a / 701.21a: "sacrifice X [filter]".
            Cost::SacrificeX(f) => CostChoice::new(
                K::SacrificeX,
                tr!("cost-choice-sacrifice-x", what = super::describe::describe_filter_plural(f)),
            )
            .candidates(mine_on_battlefield(matching(f), false)),
            // Rules 701.9a / 118.3: "discard N [filter] cards [with the same
            // name]".
            Cost::DiscardCards {
                filter,
                count,
                together,
            } => {
                let what = super::describe::describe_discarded(filter, true);
                let same_name = together.contains(&Together::Share(
                    crate::target::SharedQuality::Name,
                ));
                CostChoice::new(
                    K::Discard,
                    if same_name {
                        tr!("cost-choice-discard-count-same-name", count = *count, what = what)
                    } else {
                        tr!("cost-choice-discard-count", count = *count, what = what)
                    },
                )
                .count(*count as usize)
                .candidates(in_hand(matching(filter)))
                .together(source, together)
            }
            // Rule 701.9a: "discard a [filter] card".
            Cost::DiscardMatching(f) => {
                CostChoice::new(K::Discard, tr!("cost-choice-discard", what = super::describe::describe_discarded(f, false)))
                    .count(1)
                    .candidates(in_hand(matching(f)))
            }
            Cost::TapMatching {
                filter,
                count,
                together,
            } => CostChoice::new(
                K::Tap,
                if together.contains(&Together::Share(
                    crate::target::SharedQuality::CreatureType,
                )) {
                    tr!(
                        "cost-choice-tap-sharing-a-creature-type",
                        count = *count,
                        what = untapped_filter_plural(filter)
                    )
                } else if *count == 1 {
                    tr!("cost-choice-tap-one", what = an_untapped_filter(filter))
                } else {
                    tr!("cost-choice-tap", count = *count, what = untapped_filter_plural(filter))
                },
            )
            .count(*count)
            .candidates(mine_on_battlefield(matching(filter), true))
            .together(source, together),
            // "Return a [filter] you control to its owner's hand".
            Cost::ReturnMatching { filter, count } => CostChoice::new(
                K::Return,
                // The filter says "you control" (or the cost adds it).
                if *count == 1 {
                    tr!(
                        "cost-choice-return",
                        what = describe_filter_a(&filter.clone().you_control())
                    )
                } else {
                    tr!(
                        "cost-choice-return-count",
                        count = *count,
                        what = super::describe::describe_filter_plural(
                            &filter.clone().you_control()
                        )
                    )
                },
            )
            .count(*count as usize)
            .candidates(mine_on_battlefield(matching(filter), false)),
            // Rules 118.3 / 602.2b: "put [N] [filter cards] into [their
            // owner's] graveyard"; a card already in a graveyard can't.
            Cost::PutIntoGraveyard {
                filter,
                count,
                to: crate::effect::CardDestination::TopOfLibrary,
            } => CostChoice::new(
                K::PutIntoGraveyard,
                if *count == 1 {
                    tr!("cost-choice-put-on-top", what = describe_filter_a(filter))
                } else {
                    tr!(
                        "cost-choice-put-on-top-count",
                        count = *count,
                        what = super::describe::describe_filter_plural(filter)
                    )
                },
            )
            .count(*count as usize)
            .candidates(
                matching(filter)
                    .into_iter()
                    .filter(|id| {
                        state
                            .object(*id)
                            .is_some_and(|o| !matches!(o.zone, crate::zone::Zone::Library(_)))
                    })
                    .collect(),
            ),
            Cost::PutIntoGraveyard {
                filter,
                count,
                to: crate::effect::CardDestination::BottomOfLibraryAnyOrder,
            } => CostChoice::new(
                K::PutIntoGraveyard,
                if *count == 1 {
                    tr!("cost-choice-put-on-bottom", what = describe_filter_a(filter))
                } else {
                    tr!(
                        "cost-choice-put-on-bottom-count",
                        count = *count,
                        what = super::describe::describe_filter_plural(filter)
                    )
                },
            )
            .count(*count as usize)
            .candidates(
                matching(filter)
                    .into_iter()
                    .filter(|id| {
                        state
                            .object(*id)
                            .is_some_and(|o| !matches!(o.zone, crate::zone::Zone::Library(_)))
                    })
                    .collect(),
            ),
            Cost::PutIntoGraveyard { filter, count, .. } => CostChoice::new(
                K::PutIntoGraveyard,
                if *count == 1 {
                    tr!("cost-choice-put-into-graveyard", what = describe_filter_a(filter))
                } else {
                    tr!(
                        "cost-choice-put-into-graveyard-count",
                        count = *count,
                        what = super::describe::describe_filter_plural(filter)
                    )
                },
            )
            .count(*count as usize)
            .candidates(not_source(
                matching(filter)
                    .into_iter()
                    .filter(|id| {
                        state
                            .object(*id)
                            .is_some_and(|o| !matches!(o.zone, crate::Zone::Graveyard(_)))
                    })
                    .collect(),
            )),
            // Rule 701.3d: which one, when there's a choice.
            Cost::Unattach(filter) => {
                let attached =
                    crate::engine::costs::attached_for_cost(state, player, source, filter);
                if attached.len() < 2 {
                    continue;
                }
                CostChoice::new(
                    K::Unattach,
                    tr!("cost-choice-unattach", what = describe_filter_a(filter)),
                )
                .candidates(attached)
            }
            // Rules 602.2b / 701.26b: "untap N tapped [filter]".
            Cost::UntapMatching { filter, count } => CostChoice::new(
                K::Untap,
                super::describe::describe_cost(cost),
            )
            .count(*count)
            .candidates(
                matching(filter)
                    .into_iter()
                    .filter(|id| {
                        state
                            .object(*id)
                            .is_some_and(|o| o.is_on_battlefield() && o.tapped)
                            && !state.cant_untap_for_cost(*id)
                    })
                    .collect(),
            ),
            // Rules 118.8 / 601.2b: each option with its own choices.
            Cost::OneOf(options) => {
                let mut choice = CostChoice::new(K::OneOf, super::describe::describe_cost(cost)).count(1);
                choice.options = options
                    .iter()
                    .map(|option| CostOption {
                        // A mana option is "Pay {2}" (its symbols alone
                        // aren't a message to show).
                        description: match option {
                            Cost::Mana(m) => tr!("cost-pay-mana", mana = m.to_string()),
                            _ => super::describe::describe_cost(option),
                        },
                        label: String::new(),
                        choices: listed_cost_choices(state, player, source, std::slice::from_ref(option))
                            .into_iter()
                            .map(|(c, _)| c)
                            .collect(),
                        mana: match option {
                            Cost::Mana(m) => Some(m.to_string()),
                            _ => None,
                        },
                    })
                    .collect();
                choice
            }
            Cost::TapXMatching(filter) => CostChoice::new(
                K::TapX,
                tr!("cost-choice-tap-x", what = untapped_filter_plural(filter)),
            )
            .candidates(mine_on_battlefield(matching(filter), true)),
            // Rules 118.3 / 601.2b: "tap any number of untapped [filter]".
            Cost::TapAnyNumber(filter) => CostChoice::new(
                K::TapAny,
                tr!("cost-choice-tap-any-number", what = untapped_filter_plural(filter)),
            )
            .optional(true)
            .candidates(mine_on_battlefield(matching(filter), true)),
            // Rules 118.3 / 602.2b: "tap any number of untapped [filter]
            // with total power N or greater": each candidate's power.
            Cost::TapTotalPower { filter, power } => {
                let candidates = mine_on_battlefield(matching(filter), true);
                let mut choice = CostChoice::new(
                    K::Crew,
                    tr!(
                        "cost-choice-tap-total-power",
                        what = untapped_filter_plural(filter),
                        power = *power
                    ),
                )
                .power(*power);
                choice.values = candidates
                    .iter()
                    .map(|id| state.power(*id).unwrap_or(0))
                    .collect();
                choice.candidates(candidates)
            }
            // Rule 118.8: "tap an untapped [filter] or pay [mana]".
            Cost::TapOrPay { filter, mana } => CostChoice::new(
                K::TapOrPay,
                tr!("cost-choice-tap-or-pay", what = an_untapped_filter(filter), mana = mana.to_string()),
            )
            .count(1)
            .mana(mana)
            .candidates(mine_on_battlefield(matching(filter), true)),
            // Crew N (702.122a) / saddle N (702.171a): other untapped
            // creatures, each counting for what it counts for.
            Cost::Crew(n) | Cost::Saddle(n) => {
                let saddle = matches!(cost, Cost::Saddle(_));
                let cost = if saddle { TapCost::Saddle } else { TapCost::Crew };
                let candidates: Vec<ObjectId> =
                    mine_on_battlefield(state.permanents_controlled_by(player), true)
                        .into_iter()
                        .filter(|id| {
                            *id != source && state.is_creature(*id) && !state.cant_tap_for(*id, cost)
                        })
                        .collect();
                let mut choice = if saddle {
                    let mut c = CostChoice::new(K::Crew, tr!("cost-choice-saddle", count = *n));
                    c.done_label = Some(tr!("cost-choice-done-saddle"));
                    c
                } else {
                    CostChoice::new(K::Crew, tr!("cost-choice-crew", count = *n))
                }
                .power(*n);
                choice.values = candidates
                    .iter()
                    .map(|id| crate::mechanics::crew::counts_for(state, *id, cost))
                    .collect();
                choice.candidates(candidates)
            }
            // Rules 118.3 / 701.20a: "reveal N [filter] cards from your
            // hand that share a color".
            Cost::RevealCards {
                filter,
                count,
                together,
            } => CostChoice::new(
                K::Reveal,
                if *count == Amount::Fixed(1) {
                    tr!(
                        "cost-choice-reveal",
                        what = super::describe::describe_discarded(filter, false)
                    )
                } else if together.contains(&Together::Share(crate::target::SharedQuality::Color)) {
                    tr!(
                        "cost-choice-reveal-count-sharing-a-color",
                        count = super::describe::count_or_x(count),
                        what = super::describe::describe_discarded(filter, true)
                    )
                } else {
                    tr!(
                        "cost-choice-reveal-count",
                        count = super::describe::count_or_x(count),
                        what = super::describe::describe_discarded(filter, true)
                    )
                },
            )
            // Rule 107.3a: a count naming X is told once X is chosen.
            .count(match count {
                Amount::Fixed(n) => (*n).max(0) as usize,
                _ => 0,
            })
            .candidates(in_hand(not_source(matching(filter))))
            .together(source, together),
            // Rule 701.20a: "reveal a [filter] card from your hand".
            Cost::RevealFromHand(f) => CostChoice::new(
                K::Reveal,
                tr!("cost-choice-reveal", what = super::describe::describe_discarded(f, false)),
            )
            .count(1)
            .candidates(in_hand(matching(f))),
            // "Exile a [filter] you control" (a permanent, or a card in
            // the zone the filter names).
            Cost::ExileMatching(f) => {
                CostChoice::new(K::Exile, tr!("cost-choice-exile", what = describe_filter_a(f)))
                    .count(1)
                    .candidates(exilable(f))
            }
            // Rule 602.2b: the card named, then its mana cost with the
            // ability's mana.
            Cost::ExilePayingItsManaCost(f) => CostChoice::new(
                K::Exile,
                tr!("cost-choice-exile-paying-its-mana-cost", what = describe_filter_a(f)),
            )
            .count(1)
            .candidates(exilable(f)),
            // "Exile N [filter] or pay [mana]" (rule 118.8).
            Cost::ExileOrPay {
                filter,
                count,
                mana,
            } => CostChoice::new(
                K::ExileOrPay,
                tr!(
                    "cost-choice-exile-or-pay",
                    what = describe_counted(filter, HowMany::Exactly(*count as usize), false),
                    mana = mana.to_string()
                ),
            )
            .count(*count as usize)
            .mana(mana)
            .candidates(exilable(filter)),
            // "Discard a [filter] card or pay [mana]" (rule 118.8).
            Cost::DiscardOrPay { filter, mana } => CostChoice::new(
                K::DiscardOrPay,
                tr!("cost-choice-discard-or-pay", what = super::describe::describe_discarded(filter, false), mana = mana.to_string()),
            )
            .count(1)
            .mana(mana)
            .candidates(in_hand(matching(filter))),
            // Rules 701.9a / 119.4: "discard a [filter] card or pay N life".
            Cost::DiscardOrLife { filter, life } => {
                let mut choice = CostChoice::new(
                    K::DiscardOrLife,
                    tr!("cost-choice-discard-or-life", what = super::describe::describe_discarded(filter, false), life = *life),
                )
                .count(1)
                .candidates(in_hand(matching(filter)));
                choice.life = Some(*life);
                choice
            }
            // Rules 701.21a / 701.9a: "sacrifice a [filter] or discard a
            // [filter] card".
            Cost::SacrificeOrDiscard { sacrifice, discard } => {
                let hand = in_hand(matching(discard));
                let mut choice = CostChoice::new(
                    K::SacrificeOrDiscard,
                    tr!(
                        "cost-choice-sacrifice-or-discard",
                        sacrifice = describe_filter_a(sacrifice),
                        discard = super::describe::describe_discarded(discard, false)
                    ),
                )
                .count(1)
                .candidates(
                    mine_on_battlefield(matching(sacrifice), false)
                        .into_iter()
                        .chain(hand.iter().copied())
                        .collect(),
                );
                choice.discard = hand;
                choice
            }
            // Rule 701.4a: "behold N [quality] [and exile it]".
            Cost::Behold {
                filter,
                count,
                exile,
            } => CostChoice::new(
                K::Behold,
                if *exile {
                    tr!("cost-choice-behold-and-exile", what = describe_qualities(filter, *count))
                } else {
                    tr!("cost-choice-behold", what = describe_qualities(filter, *count))
                },
            )
            .count(*count as usize)
            .candidates(beholdable(matching(filter))),
            // Rule 701.61a: forage: three cards from your graveyard or a
            // Food you control ("or pay [mana]": neither).
            Cost::Forage | Cost::ForageOrPay { .. } => {
                let mana = match cost {
                    Cost::ForageOrPay { mana } => Some(mana.to_string()),
                    _ => None,
                };
                let graveyard = not_source(state.player(player).graveyard.clone());
                let foods = mine_on_battlefield(
                    matching(&ObjectFilter::permanent().subtype("Food")),
                    false,
                );
                let mut choice = CostChoice::new(
                    K::Forage,
                    match &mana {
                        Some(m) => tr!("cost-choice-forage-or-pay", mana = m),
                        None => tr!("cost-choice-forage"),
                    },
                )
                .count(3)
                .optional(mana.is_some())
                .candidates(foods.into_iter().chain(graveyard.iter().copied()).collect());
                choice.mana = mana;
                choice.exile = graveyard;
                choice
            }
            // Rule 701.59a: "collect evidence N": cards in your graveyard
            // (not the card being cast) with total mana value N or more.
            Cost::CollectEvidence(amount) => {
                let candidates = not_source(state.player(player).graveyard.clone());
                let fixed = match amount {
                    Amount::Fixed(n) => Some((*n).max(0) as u32),
                    _ => None,
                };
                let mut choice = CostChoice::new(
                    K::CollectEvidence,
                    match fixed {
                        Some(n) => tr!("cost-choice-collect-evidence", count = n),
                        None => tr!("cost-choice-collect-evidence-x"),
                    },
                );
                choice.values = candidates
                    .iter()
                    .map(|id| crate::mechanics::collect_evidence::mana_value(state, *id) as i32)
                    .collect();
                choice.mana_value = fixed;
                choice.candidates(candidates)
            }
            // Rules 701.68a-b: "blight N" / "blight X": a creature you
            // control that can have the counters.
            Cost::Blight(_) | Cost::BlightX { .. } => CostChoice::new(
                K::Blight,
                match cost {
                    Cost::Blight(n) => tr!("cost-choice-blight", count = *n),
                    _ => tr!("cost-choice-blight-x"),
                },
            )
            .count(1)
            .candidates(crate::mechanics::blight::blightable(state, player)),
            Cost::BlightOrPay { count, mana } => {
                CostChoice::new(
                    K::BlightOrPay,
                    tr!("cost-choice-blight-or-pay", count = *count, mana = mana.to_string()),
                )
                    .count(1)
                    .mana(mana)
                    .candidates(crate::mechanics::blight::blightable(state, player))
            }
            // Rule 701.67a: artifacts and creatures tapped in place of the
            // waterbend cost's generic mana (not the permanent whose {T}
            // is in the same cost).
            Cost::Waterbend(m) => CostChoice::new(
                K::Waterbend,
                tr!("cost-choice-waterbend", mana = m.to_string()),
            )
            .count(if m.x_count() > 0 {
                0
            } else {
                m.generic() as usize
            })
            .mana(m)
            .optional(true)
            .candidates(
                tappable_artifacts_and_creatures(state, player)
                    .into_iter()
                    .filter(|id| !(*id == source && costs.contains(&Cost::Tap)))
                    .collect(),
            ),
            // Rule 602.1e: creatures tapped in place of generic mana.
            Cost::MayTapCreaturesForMana => CostChoice::new(
                K::TapForMana,
                tr!("cost-choice-tap-for-mana"),
            )
            .optional(true)
            .candidates(
                mine_on_battlefield(state.permanents_controlled_by(player), true)
                    .into_iter()
                    .filter(|id| *id != source && state.is_creature(*id))
                    .collect(),
            ),
            // Rule 122.1: "remove N [kind] counters from [among] [filter]".
            Cost::RemoveCountersFrom {
                from,
                counter,
                count,
                one_object,
            } => {
                // Rule 107.3a: a count naming X is told once X is chosen.
                let fixed = match count {
                    Amount::Fixed(n) => Some((*n).max(0) as u32),
                    _ => None,
                };
                let mut counters = vec![];
                // Rules 118.3 / 122.1: as paying checks it
                // (`counters_removable_for_cost`).
                for id in matching(from).into_iter().filter(|id| {
                    crate::engine::costs::counters_removable_for_cost(
                        state, player, from, *id, source,
                    )
                }) {
                    let mut its = state.removable_counters(id);
                    its.retain(|(kind, _)| counter.as_ref().is_none_or(|c| c == kind));
                    let enough = its.iter().map(|(_, n)| n).sum::<u32>() >= fixed.unwrap_or(0);
                    if enough || !one_object {
                        counters.extend(its.into_iter().map(|(kind, n)| (id, kind, n)));
                    }
                }
                let counters_words = match (fixed, counter) {
                    (Some(n), Some(c)) => super::describe::counters_in_words(n, c),
                    (Some(n), None) => tr!("cost-choice-counters", count = n),
                    (None, Some(c)) => tr!(
                        "cost-choice-x-counters-of-kind",
                        counter = super::describe::counter_name(c)
                    ),
                    (None, None) => tr!("cost-choice-x-counters"),
                };
                let mut choice = CostChoice::new(
                    if fixed.is_some() { K::RemoveCounters } else { K::RemoveCountersX },
                    if *one_object {
                        tr!(
                            "cost-choice-remove-counters-from-one",
                            counters = counters_words,
                            what = describe_filter_a(from)
                        )
                    } else {
                        tr!(
                            "cost-choice-remove-counters",
                            counters = counters_words,
                            what = super::describe::describe_filter_plural(from)
                        )
                    },
                )
                .count(fixed.unwrap_or(0) as usize);
                choice.counters = counters;
                choice.one_object = *one_object;
                choice
            }
            // No client choice: these name nothing. Listed one by one (no
            // `_` arm) so a new cost fails to compile here until someone
            // decides whether the client must choose something for it.
            // Paid with the payment's mana sources and pool.
            Cost::Mana(_)
            // This object itself: tapped, untapped, sacrificed, exiled,
            // returned, discarded, revealed or exerted.
            | Cost::Tap
            | Cost::Untap
            | Cost::SacrificeThis
            | Cost::ExileThis
            | Cost::ReturnThisToHand
            | Cost::PutThisOnBottomOfLibrary
            // Rule 701.17a: the top cards, nothing to choose.
            | Cost::Mill(_)
            | Cost::ExileTopOfLibrary(_)
            // Rule 706.1: rolled as it's paid.
            | Cost::RollDie { .. }
            | Cost::DiscardThis
            | Cost::ExileThisFromHand
            | Cost::RevealThis
            // Rule 701.20a: the type the activator secretly chose.
            | Cost::RevealChosenCreatureType
            // The player the activator secretly chose.
            | Cost::RevealChosenPlayer
            | Cost::ExertThis
            // Counters of a fixed kind and number on this permanent.
            | Cost::Loyalty(_)
            | Cost::RemoveCounters { .. }
            | Cost::PutCounter { .. }
            // A number of life fixed by the card or computed by the engine.
            | Cost::PayLife(_)
            | Cost::OpponentGainsLife(_)
            // Rule 107.14: energy counters, a fixed number.
            | Cost::PayEnergy(_)
            // Rule 601.2f: computed by the engine, or the X announced.
            | Cost::PayEnergyAmount(_)
            | Cost::PayLifeAmount(_)
            | Cost::PayLifeForCommanderColors
            // Rules 107.3a / 601.2b: the number is the X the action announces
            // (`has_x` / `x_life`).
            | Cost::RemoveXCounters(_)
            | Cost::PayXLife
            | Cost::LoyaltyMinusX
            | Cost::ChooseX { .. }
            // Rules 701.9b / 701.9a / 118.8: nobody chooses ("at random",
            // "your hand", "all [filter]").
            // Mana, added to the total cost.
            | Cost::ManaCostOf(_)
            | Cost::DiscardAtRandom
            | Cost::DiscardCardsAtRandom(_)
            | Cost::DiscardXAtRandom
            | Cost::DiscardHand
            // Rule 701.20a: the whole hand.
            | Cost::RevealHand
            | Cost::SacrificeAll(_) => continue,
            // Rule 119.4: a spell's "pay N life or pay [mana]" is offered as
            // `CastInfo::life_or_pay` (answered with `AdditionalCost::PayLife`);
            // only spells' additional costs have one.
            Cost::LifeOrPay { .. } => continue,
        };
        let mut choice = choice;
        // Rule 601.2b: the candidates for each type that may be chosen,
        // listed as though it were the source's chosen type.
        if type_chosen_with_cost && !std::ptr::eq(cost, original) {
            let types: BTreeSet<String> = choice
                .candidates
                .iter()
                .filter_map(|c| state.characteristics_arc(*c))
                .flat_map(|c| c.subtypes.clone())
                .filter(|t| crate::subtypes::creature_type_named(t).is_some())
                .collect();
            for t in types {
                let mut probe = state.clone();
                if let Some(o) = probe.object_mut(source) {
                    o.chosen_creature_type = Some(t.clone());
                }
                let of_type =
                    listed_cost_choices(&probe, player, source, std::slice::from_ref(original))
                        .into_iter()
                        .flat_map(|(c, _)| c.candidates)
                        .collect();
                choice.by_creature_type.insert(t, of_type);
            }
        }
        // Rules 118.3 / 602.2b: {T} taps the source, so it isn't one of
        // the untapped permanents another cost taps ("{T}, Tap ten untapped
        // Elves you control").
        if costs.contains(&Cost::Tap)
            && matches!(
                choice.kind,
                K::Tap | K::TapX | K::TapAny | K::TapOrPay | K::Crew
            )
        {
            choice.keep(|c| c != source);
        }
        // Rule 107.3a: an "exile any number" cost's candidates depend on X
        // only through its filter; a total naming X ("with total mana value
        // X") is told in `mana_value` once X is announced.
        let names_x = match cost {
            Cost::ExileAnyNumber { filter, .. } => {
                let mut fixed = filter.clone();
                fixed.fix_x(0);
                fixed != *filter
            }
            other => other.names_x(),
        };
        out.push((choice, names_x));
    }
    out
}

/// Untapped artifacts and creatures `player` controls (rule 701.67a: what
/// may be tapped for a waterbend cost).
pub(crate) fn tappable_artifacts_and_creatures(
    state: &GameState,
    player: PlayerId,
) -> Vec<ObjectId> {
    state
        .permanents_controlled_by(player)
        .into_iter()
        .filter(|id| {
            !state.object(*id).is_some_and(|o| o.tapped)
                && state
                    .characteristics_arc(*id)
                    .is_some_and(|c| c.is_creature() || c.has_type(CardType::Artifact))
        })
        .collect()
}

/// Rule 702.180a: the creatures `player` could tap for a harmonize cost.
pub(crate) fn harmonize_candidates(state: &GameState, player: PlayerId) -> Vec<ObjectId> {
    state
        .permanents_controlled_by(player)
        .into_iter()
        .filter(|id| crate::mechanics::harmonize::can_tap_for_harmonize(state, player, *id))
        .collect()
}

/// The additional costs (rule 118.8) `player` pays for `choices` with the
/// first candidates that work, as a client would by taking each choice's
/// first candidates: each cost takes objects the costs before it didn't
/// and leaves those after it enough (rules 601.2b / 118.3), an optional one
/// is left unpaid, and "or pay
/// [mana]" pays the mana when there's nothing to name. Where what's named
/// decides which mana is left, `attempt` says which of the ways it is. `x` is
/// the X announced (107.3a). `None` when one of them can't be paid.
pub(crate) fn first_payment(
    state: &GameState,
    player: PlayerId,
    choices: Vec<CostChoice>,
    x: u32,
    attempt: &Attempt,
) -> Option<Vec<AdditionalCost>> {
    let mut additional: Vec<AdditionalCost> = vec![];
    let mut choices = std::collections::VecDeque::from(choices);
    while let Some(mut choice) = choices.pop_front() {
        // Rules 601.2b / 118.3: each cost takes objects the costs
        // before it didn't (two "exile a creature card" costs, two
        // cards).
        let used: Vec<ObjectId> = additional.iter().flat_map(objects_paid).collect();
        choice.keep(|c| !used.contains(&c));
        leave_enough(&mut choice, choices.make_contiguous(), &used, x as usize);
        let first = |n: usize| {
            choice
                .candidates
                .iter()
                .take(n)
                .copied()
                .collect::<Vec<_>>()
        };
        let most = choice
            .max
            .unwrap_or(usize::MAX)
            .min(choice.candidates.len());
        use CostChoiceKind as K;
        match choice.kind {
            K::Sacrifice if choice.candidates.is_empty() => return None,
            // "Sacrifice one or more": the fewest allowed; then the most, for
            // a cost that each of them reduces (601.2f).
            K::SacrificeAny => {
                let sizes = choice.count..=most;
                let sacrificed = if attempt.nth == 0 {
                    attempt.more.set(attempt.more.get() || most > choice.count);
                    first_set(state, player, &choice, sizes)
                } else {
                    first_set(state, player, &choice, sizes.rev())
                };
                additional.extend(sacrificed?.into_iter().map(AdditionalCost::Sacrifice));
            }
            // "Or pay": with nothing to sacrifice, the mana is paid instead.
            K::Sacrifice | K::SacrificeOrPay if choice.candidates.is_empty() => {}
            K::Sacrifice | K::SacrificeOrPay => additional.extend(
                sparing_mana(state, player, choice, 1, attempt)?
                    .into_iter()
                    .map(AdditionalCost::Sacrifice),
            ),
            // Rule 701.4a: with nothing to behold, the mana is paid instead.
            K::BeholdOrPay => {
                if let Some(c) = choice.candidates.first() {
                    additional.push(AdditionalCost::Behold(*c))
                }
            }
            K::Discard => additional.extend(
                first_set(state, player, &choice, choice.count..=choice.count)?
                    .into_iter()
                    .map(AdditionalCost::Discard),
            ),
            K::Untap if choice.candidates.len() < choice.count => return None,
            K::Untap => additional.push(AdditionalCost::Untap(first(choice.count))),
            // Rule 118.8: any option whose objects are there. Whether there's
            // mana for it isn't known yet, so each is an `attempt`, and then
            // each with another way of paying it.
            K::OneOf => {
                let payable = |attempt: &Attempt| -> Vec<_> {
                    let options = choice.options.iter().enumerate();
                    options
                        .filter_map(|(i, option)| {
                            let mut choices = option.choices.clone();
                            for c in &mut choices {
                                c.keep(|o| !used.contains(&o));
                            }
                            let rest = first_payment(state, player, choices, x, attempt)?;
                            Some((i, rest))
                        })
                        .collect()
                };
                let options = payable(&Attempt::first()).len();
                let of_each = Attempt::nth(attempt.nth / options.max(1));
                let mut ways = payable(&of_each);
                if ways.is_empty() {
                    return None;
                }
                let way = attempt.nth % ways.len();
                if way + 1 < ways.len() || of_each.more.get() {
                    attempt.more.set(true);
                }
                let (i, rest) = ways.swap_remove(way);
                additional.push(AdditionalCost::OneOf(i));
                additional.extend(rest);
            }
            K::Tap => {
                let count = choice.count;
                let tapped = sparing_mana(state, player, choice, count, attempt)?;
                additional.push(AdditionalCost::Tap(tapped));
            }
            // Every candidate that adds to the total: one with negative power
            // (107.1b) takes from it.
            K::Crew => {
                let worth = choice.candidates.iter().zip(&choice.values);
                let adding = worth.filter(|(_, value)| **value > 0).map(|(c, _)| *c);
                additional.push(AdditionalCost::Tap(adding.collect()));
            }
            // Every candidate: the most a "for each tapped this way"
            // reduction could take off.
            K::TapAny if choice.candidates.is_empty() => {}
            K::TapAny => additional.push(AdditionalCost::Tap(choice.candidates.clone())),
            // With nothing to tap, the mana is paid instead.
            K::TapOrPay if choice.candidates.is_empty() => {}
            K::TapOrPay => additional.push(AdditionalCost::Tap(sparing_mana(
                state, player, choice, 1, attempt,
            )?)),
            // Rule 107.3a: as many as the X announced.
            K::TapX | K::SacrificeX | K::ReturnX => {
                let kind = choice.kind;
                let named = sparing_mana(state, player, choice, x as usize, attempt)?;
                match kind {
                    K::TapX if named.is_empty() => {}
                    K::TapX => additional.push(AdditionalCost::Tap(named)),
                    K::SacrificeX => {
                        additional.extend(named.into_iter().map(AdditionalCost::Sacrifice));
                    }
                    _ => additional.extend(named.into_iter().map(AdditionalCost::Return)),
                }
            }
            K::DiscardX if choice.candidates.len() < x as usize => return None,
            K::DiscardX => {
                additional.extend(first(x as usize).into_iter().map(AdditionalCost::Discard))
            }
            // With X announced they ask for a number (`cost_choices_with_x`).
            K::ExileX | K::RemoveCountersX => {}
            // Rule 107.3a: "reveal X cards" with X = 0 reveals none.
            K::Reveal => additional.extend(
                first_set(state, player, &choice, choice.count..=choice.count)?
                    .into_iter()
                    .map(AdditionalCost::Reveal),
            ),
            K::Exile if choice.candidates.is_empty() => return None,
            K::Exile => additional.push(AdditionalCost::Exile(choice.candidates[0])),
            // With too few cards to exile, the mana is paid instead.
            K::ExileOrPay if choice.candidates.len() >= choice.count => {
                additional.extend(first(choice.count).into_iter().map(AdditionalCost::Exile))
            }
            K::ExileOrPay => {}
            // Optional: tried without it.
            K::Casualty => {}
            // The first counters listed, as many as it takes.
            K::RemoveCounters => {
                let mut left = choice.count as u32;
                let mut named = vec![];
                let first = choice.counters.first().map(|(id, ..)| *id);
                for (id, kind, n) in &choice.counters {
                    if choice.one_object && Some(*id) != first {
                        break;
                    }
                    let take = left.min(*n);
                    if take > 0 {
                        named.push((*id, kind.clone(), take));
                        left -= take;
                    }
                }
                if left > 0 {
                    return None;
                }
                additional.push(AdditionalCost::RemoveCountersOfKind(named));
            }
            // "Return a [filter] you control to its owner's hand"
            // (`Cost::ReturnMatching`; the keywords' alternative
            // costs that return one are tried below).
            K::Return if choice.candidates.len() < choice.count => return None,
            K::Return => additional.extend(
                choice.candidates[..choice.count]
                    .iter()
                    .map(|c| AdditionalCost::Return(*c)),
            ),
            K::Unattach => additional.push(AdditionalCost::Unattach(*choice.candidates.first()?)),
            K::PutIntoGraveyard if choice.candidates.len() < choice.count => return None,
            K::PutIntoGraveyard => additional.extend(
                choice.candidates[..choice.count]
                    .iter()
                    .map(|c| AdditionalCost::PutIntoGraveyard(*c)),
            ),
            // Only asked for by an alternative cost (tried below).
            K::Harmonize | K::Emerge => {}
            // Optional: tried without it.
            K::Conspire => {}
            // Optional: `castable` tries each way.
            K::Offering => {}
            // With nothing to discard, the life is paid instead.
            K::DiscardOrLife => match choice.candidates.first() {
                Some(c) => additional.push(AdditionalCost::Discard(*c)),
                None => additional.push(AdditionalCost::PayLife),
            },
            // With nothing to discard, the mana is paid instead.
            K::DiscardOrPay => {
                if let Some(c) = choice.candidates.first() {
                    additional.push(AdditionalCost::Discard(*c))
                }
            }
            K::SacrificeOrDiscard => match choice.candidates.first() {
                None => return None,
                Some(c) if choice.discard.contains(c) => {
                    additional.push(AdditionalCost::Discard(*c))
                }
                Some(c) => additional.push(AdditionalCost::Sacrifice(*c)),
            },
            K::Behold if choice.candidates.len() < choice.count => return None,
            K::Behold => {
                additional.extend(first(choice.count).into_iter().map(AdditionalCost::Behold))
            }
            // "Exile N cards": the first N.
            K::ExileAny if choice.count > 0 => additional.extend(
                first_set(state, player, &choice, choice.count..=most)?
                    .into_iter()
                    .map(AdditionalCost::Exile),
            ),
            // As many as may be named: the most any requirement could ask
            // for ("exile X cards" with X = 0 allows none).
            K::ExileAny => additional.extend(
                first_set(state, player, &choice, (0..=most).rev())?
                    .into_iter()
                    .map(AdditionalCost::Exile),
            ),
            // Rule 701.61a: a Food, else three cards from the
            // graveyard, else (with "or pay [mana]") the mana.
            K::Forage => {
                let food = choice.candidates.iter().find(|c| !choice.exile.contains(c));
                if let Some(c) = food {
                    additional.push(AdditionalCost::Sacrifice(*c));
                } else if choice.exile.len() >= choice.count {
                    additional.extend(
                        choice.exile[..choice.count]
                            .iter()
                            .copied()
                            .map(AdditionalCost::Exile),
                    );
                } else if choice.mana.is_none() {
                    return None;
                }
            }
            // Rule 701.59a: the first candidates that reach N (all of them
            // when N is computed later); none can't (701.59b).
            K::CollectEvidence => {
                let mut named = vec![];
                let mut total = 0;
                for id in &choice.candidates {
                    if choice.mana_value.is_some_and(|n| total >= n) {
                        break;
                    }
                    named.push(*id);
                    total += crate::mechanics::collect_evidence::mana_value(state, *id);
                }
                if choice.mana_value.is_some_and(|n| total < n) {
                    return None;
                }
                additional.push(AdditionalCost::CollectEvidence(named));
            }
            K::Choose if choice.candidates.is_empty() => return None,
            K::Choose => additional.push(AdditionalCost::Choose(choice.candidates[0])),
            // Rule 601.2b: a creature type one of the player's own
            // creatures or creature cards in hand has; else any will do.
            K::CreatureType => {
                let mine = state
                    .player(player)
                    .hand
                    .iter()
                    .copied()
                    .chain(state.permanents_controlled_by(player));
                let named = mine
                    .filter_map(|o| state.characteristics(o))
                    .flat_map(|c| c.subtypes)
                    .find(|t| crate::subtypes::creature_type_named(t).is_some());
                let named = named.unwrap_or_else(|| crate::subtypes::CREATURE_TYPES[0].to_string());
                additional.push(AdditionalCost::CreatureType(named));
            }
            K::Blight if choice.candidates.is_empty() => return None,
            K::Blight => additional.push(AdditionalCost::Blight(choice.candidates[0])),
            // Rule 701.68a: with no creature to blight, the mana is paid.
            K::BlightOrPay => {
                if let Some(c) = choice.candidates.first() {
                    additional.push(AdditionalCost::Blight(*c))
                }
            }
            // Optional ways to pay part of the cost: mana is tried instead.
            K::Convoke | K::Delve | K::TapForMana | K::Improvise | K::Teamwork => {}
            // A waterbend cost: its permanents that make no mana help, up to
            // the X announced where it's {X}.
            K::Waterbend => {
                let helpers: Vec<ObjectId> = choice
                    .candidates
                    .iter()
                    .copied()
                    .filter(|c| !makes_mana(state, *c))
                    .take(if choice.count == 0 {
                        x as usize
                    } else {
                        choice.count
                    })
                    .collect();
                if !helpers.is_empty() {
                    additional.push(AdditionalCost::Waterbend(helpers));
                }
            }
        }
    }
    Some(additional)
}

/// How many of its candidates `choice` takes at least, each for good or
/// tapped, with `x` the X announced; 0 where it can be paid without.
fn objects_needed(choice: &CostChoice, x: usize) -> usize {
    use CostChoiceKind as K;
    match choice.kind {
        _ if choice.optional => 0,
        K::Sacrifice | K::Exile | K::Unattach => 1,
        K::SacrificeAny | K::ExileAny | K::Discard | K::Tap | K::Return | K::PutIntoGraveyard => {
            choice.count
        }
        K::SacrificeX | K::DiscardX | K::ReturnX | K::TapX => x,
        _ => 0,
    }
}

/// Rules 118.3 / 602.2b: one object pays one cost. Keeps the candidates of
/// `choice` that leave each of the costs after it (`rest`) as many as it needs
/// ("sacrifice a green creature and a blue creature": not the only blue one
/// for the green one), `used` being taken already. All of them if none does.
fn leave_enough(choice: &mut CostChoice, rest: &[CostChoice], used: &[ObjectId], x: usize) {
    // For each object the rest needs, those that will do.
    let mut wanted: Vec<Vec<ObjectId>> = vec![];
    for cost in rest {
        let will_do = cost.candidates.iter().copied();
        let will_do: Vec<ObjectId> = will_do.filter(|c| !used.contains(c)).collect();
        wanted.extend(vec![will_do; objects_needed(cost, x)]);
    }
    let one = |c: &ObjectId| can_all_have_one(&wanted, *c);
    let shared = |c: &ObjectId| wanted.iter().any(|will_do| will_do.contains(c));
    // With more to choose from than there are costs, nothing can run out.
    if wanted.iter().all(|will_do| will_do.len() > wanted.len()) {
        return;
    }
    let candidates = choice.candidates.iter();
    let kept: Vec<ObjectId> = candidates
        .filter(|c| !shared(c) || one(c))
        .copied()
        .collect();
    if !kept.is_empty() {
        choice.keep(|c| kept.contains(&c));
    }
}

/// Whether each of `wanted` can have an object of its own among those that
/// will do for it, none of them `without`.
fn can_all_have_one(wanted: &[Vec<ObjectId>], without: ObjectId) -> bool {
    /// Gives `i` an object, moving those that have one to others.
    fn give(
        i: usize,
        wanted: &[Vec<ObjectId>],
        tried: &mut Vec<ObjectId>,
        has: &mut BTreeMap<ObjectId, usize>,
    ) -> bool {
        wanted[i].iter().any(|c| {
            if tried.contains(c) {
                return false;
            }
            tried.push(*c);
            let free = match has.get(c).copied() {
                Some(other) => give(other, wanted, tried, has),
                None => true,
            };
            if free {
                has.insert(*c, i);
            }
            free
        })
    }
    let mut has = BTreeMap::new();
    (0..wanted.len()).all(|i| give(i, wanted, &mut vec![without], &mut has))
}

/// Which of the ways to pay costs that name objects [`first_payment`] takes,
/// where that decides which mana is left to pay with, or how much is needed.
pub(crate) struct Attempt {
    nth: usize,
    /// There may be another way after this one.
    more: std::cell::Cell<bool>,
}

/// How many ways [`Attempt::each`] tries.
const MAX_ATTEMPTS: usize = 40;

impl Attempt {
    fn nth(nth: usize) -> Attempt {
        Attempt {
            nth,
            more: std::cell::Cell::new(false),
        }
    }

    /// The way that spares the most mana sources.
    pub(crate) fn first() -> Attempt {
        Attempt::nth(0)
    }

    /// What `try_it` finds with the first way that works.
    pub(crate) fn each<R>(mut try_it: impl FnMut(&Attempt) -> Option<R>) -> Option<R> {
        for nth in 0..MAX_ATTEMPTS {
            let attempt = Attempt::nth(nth);
            let found = try_it(&attempt);
            if found.is_some() || !attempt.more.get() {
                return found;
            }
        }
        None
    }
}

/// `count` of `choice`'s candidates that pay it together, those that make
/// mana only if it takes them: what's tapped or sacrificed for the cost can't
/// be tapped or sacrificed for mana too (rules 118.3, 601.2g-h). When it does
/// take some, which ones may matter: each set that differs is an `attempt`.
fn sparing_mana(
    state: &GameState,
    player: PlayerId,
    mut choice: CostChoice,
    count: usize,
    attempt: &Attempt,
) -> Option<Vec<ObjectId>> {
    let _layers = state.layer_session();
    if choice.candidates.len() > count {
        choice
            .candidates
            .sort_by_cached_key(|c| makes_mana(state, *c));
    }
    let first = first_set(state, player, &choice, count..=count)?;
    if choice.candidates.len() == count || !first.iter().any(|c| makes_mana(state, *c)) {
        return Some(first);
    }
    // Objects with the same characteristics and as much attached to them make
    // the same mana.
    let attached = |id| {
        let to_it = state.permanents().filter(|a| a.attached_to == Some(id));
        to_it.count()
    };
    let kinds: Vec<_> = choice
        .candidates
        .iter()
        .map(|c| (state.characteristics_arc(*c), attached(*c)))
        .collect();
    let kind = |i: usize| kinds.iter().position(|k| *k == kinds[i]);
    let mut seen = std::collections::BTreeSet::new();
    let differs = |set: &Vec<usize>| {
        let mut key: Vec<_> = set.iter().map(|i| kind(*i)).collect();
        key.sort_unstable();
        seen.insert(key)
    };
    let nth = super::each_combination(choice.candidates.len(), count)
        .take(MAX_SETS)
        .filter(differs)
        .map(|set| {
            set.into_iter()
                .map(|i| choice.candidates[i])
                .collect::<Vec<_>>()
        })
        .filter(|set| pays_together(state, player, &choice, set))
        .nth(attempt.nth);
    attempt.more.set(attempt.more.get() || nth.is_some());
    nth.or(Some(first))
}

/// The creatures `player` taps for teamwork `power` (rule 702.194a), none of
/// them `used` for another cost: those that make no mana, and of the others no
/// more than it takes, as what's tapped for it can't be tapped for mana too
/// (601.2g-h). Which of the others may matter: each set is an `attempt`.
pub(crate) fn teamwork_payment(
    state: &GameState,
    player: PlayerId,
    power: u32,
    used: &[ObjectId],
    attempt: &Attempt,
) -> Option<Vec<ObjectId>> {
    use crate::engine::tap_to_pay::{Tappable, can_tap};
    let _layers = state.layer_session();
    let worth = |id| crate::mechanics::crew::counts_for(state, id, TapCost::Teamwork);
    let (makers, idle): (Vec<_>, Vec<_>) = state
        .permanents_controlled_by(player)
        .into_iter()
        .filter(|id| can_tap(state, player, *id, Tappable::Creature) && !used.contains(id))
        .map(|id| (id, worth(id)))
        .filter(|(_, worth)| *worth > 0)
        .partition(|(id, _)| makes_mana(state, *id));
    let total = |set: &[(ObjectId, i32)]| set.iter().map(|(_, worth)| worth).sum::<i32>();
    let missing = power as i32 - total(&idle);
    let sets: Vec<Vec<_>> = (0..=makers.len())
        .flat_map(|size| super::each_combination(makers.len(), size))
        .take(MAX_SETS)
        .map(|set| set.into_iter().map(|i| makers[i]).collect())
        // Enough, and none of them for nothing.
        .filter(|set: &Vec<_>| {
            let spare = total(set) - missing;
            spare >= 0 && set.iter().all(|(_, worth)| *worth > spare)
        })
        .take(attempt.nth + 2)
        .collect();
    attempt
        .more
        .set(attempt.more.get() || sets.len() > attempt.nth + 1);
    let set = sets.get(attempt.nth).or(sets.first())?;
    Some(idle.iter().chain(set).map(|(id, _)| *id).collect())
}

/// How many sets of candidates [`first_set`] judges for one cost.
const MAX_SETS: usize = 5_000;

/// Rules 118.3 / 602.2b: the first of `choice`'s candidates that pay it
/// together ("three cards with different names"), as many as one of `sizes`,
/// in that order.
fn first_set(
    state: &GameState,
    player: PlayerId,
    choice: &CostChoice,
    sizes: impl DoubleEndedIterator<Item = usize>,
) -> Option<Vec<ObjectId>> {
    let n = choice.candidates.len();
    let _layers = state.layer_session();
    sizes
        .flat_map(|size| super::each_combination(n, size))
        .map(|set| {
            set.into_iter()
                .map(|i| choice.candidates[i])
                .collect::<Vec<_>>()
        })
        .take(MAX_SETS)
        .find(|set| pays_together(state, player, choice, set))
}

/// Whether `set` of `choice`'s candidates is what it asks for of them
/// together.
fn pays_together(
    state: &GameState,
    player: PlayerId,
    choice: &CostChoice,
    set: &[ObjectId],
) -> bool {
    choice.together.as_ref().is_none_or(|(source, together)| {
        let ctx = crate::state::ResolutionContext::new(player, *source);
        let holds = |t| crate::engine::targets::together_holds(state, t, set, &ctx);
        together.iter().all(holds)
    })
}

/// Whether a permanent has a mana ability (so tapping it to help pay would
/// cost that mana).
pub(super) fn makes_mana(state: &GameState, id: ObjectId) -> bool {
    state
        .ability_list(id)
        .iter()
        .any(|a| matches!(a, Ability::Activated(x) if x.mana_ability))
}
