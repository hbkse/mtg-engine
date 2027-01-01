//! Costs (rule 118).

use super::return_matching_or_filter;
use crate::effect::Amount;
use crate::mana::ManaCost;
use crate::object::CounterKind;
use crate::target::ObjectFilter;
use serde::{Deserialize, Serialize};

/// A cost paid by tapping creatures, each counting for its power: what a
/// permanent became tapped to pay (`GameEvent::Tapped`), and what a static
/// ability changes the count of (`StaticAbility::CountsForTapCosts`).
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum TapCost {
    /// Teamwork (rule 702.194a): an additional cost of a spell.
    Teamwork,
    /// Crew (rule 702.122b: the creature "crews a Vehicle").
    Crew,
    /// Saddle (rule 702.171c: the creature "saddles" the permanent).
    Saddle,
    /// Station (rule 702.184a: "a number of charge counters ... equal to
    /// the tapped creature's power"). Only static abilities name it (rule
    /// 702.184c); station's own cost is a plain "tap another untapped
    /// creature" (`Cost::TapMatching`).
    Station,
}

impl TapCost {
    /// What a `StationsUsingToughness` saved before
    /// `StaticAbility::CountsForTapCosts` covered other costs applies to.
    pub(super) fn station_only() -> Vec<TapCost> {
        vec![TapCost::Station]
    }
}

/// Parts of an activation cost (rule 118).
#[allow(clippy::large_enum_variant)]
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
pub enum Cost {
    /// `{T}` (rule 107.5): tap this permanent.
    Tap,
    /// `{Q}` (rule 107.6): untap this permanent; like `{T}`, a creature's
    /// ability needs it to have been under its controller's control since
    /// their most recent turn began.
    Untap,
    Mana(ManaCost),
    SacrificeThis,
    /// Rules 107.7 / 606.4: the loyalty symbol: put on (positive) or remove
    /// (negative) loyalty counters; an ability with this cost is a loyalty
    /// ability (606.2).
    Loyalty(i32),
    /// "Sacrifice a creature" / "Sacrifice another creature": the permanent
    /// is named in the payment (`AdditionalCost::Sacrifice`).
    SacrificeMatching(ObjectFilter),
    /// "Discard a card": the card is named in the payment
    /// (`AdditionalCost::Discard`).
    DiscardCard,
    /// "Discard a [filter] card" (rule 701.9a): a card in hand matching the
    /// filter, named in the payment (`AdditionalCost::Discard`).
    DiscardMatching(ObjectFilter),
    /// "Discard [count] [filter] cards [that ...]" (rules 118.3, 701.9a):
    /// exactly `count` different cards in hand matching the filter, named
    /// in the payment (`AdditionalCost::Discard`, one each), meeting
    /// `together` as a whole ("two nonland cards with the same name":
    /// `Together::Share(SharedQuality::Name)`, rule 201.2). Written with
    /// `Cost::discard_cards`.
    DiscardCards {
        filter: ObjectFilter,
        count: u32,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        together: Vec<crate::target::Together>,
    },
    /// "Reveal a [filter] card from your hand" (rule 701.20a): the card is
    /// named in the payment (`AdditionalCost::Reveal`); it's among the
    /// objects that paid the cost ("the revealed card").
    RevealFromHand(ObjectFilter),
    /// "Reveal [count] [filter] cards from your hand [that ...]" (rules
    /// 118.3, 701.20a): exactly `count` different cards in hand matching
    /// the filter, named in the payment (`AdditionalCost::Reveal`, one
    /// each), meeting `together` as a whole ("that share a color":
    /// `Together::Share(SharedQuality::Color)`, rule 105.2c: colorless
    /// shares none). They stay in hand. Written with `Cost::reveal_cards`;
    /// "reveal X [filter] cards" (107.3a, X announced as it's activated)
    /// has the count `Amount::X` (`Cost::reveal_x_cards`). (Saved before
    /// it took an amount, the count was a number.)
    RevealCards {
        filter: ObjectFilter,
        #[serde(deserialize_with = "crate::effect::amount_or_number")]
        count: Amount,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        together: Vec<crate::target::Together>,
    },
    /// "Reveal the creature type you chose" (rule 701.20a): the source's
    /// secretly chosen type (`Effect::ChooseCreatureTypeAmong`) becomes
    /// public. Only the player who chose it can pay this (A Killer Among
    /// Us's ruling: a player who gains control of the permanent can't).
    RevealChosenCreatureType,
    /// "Reveal the player you chose" (rules 701.20a, 607.2d): the player
    /// secretly chosen for the source (`Effect::ChooseOpponent`) becomes
    /// public. Only the player who chose them can pay this (Stalking
    /// Leonin's ruling: one who gained control of the permanent can't, nor
    /// the controller of one no player was chosen for).
    RevealChosenPlayer,
    /// "Reveal your hand" (rule 701.20a): every card in it, none included
    /// and whether or not it's revealed already (Land Grant's ruling).
    RevealHand,
    /// "Remove N [kind] counters from this permanent" (rule 122.1).
    RemoveCounters {
        counter: CounterKind,
        count: u32,
    },
    /// "Remove N [kind] counters from [among] [filter]" (rule 122.1):
    /// counters of that kind, or of any kinds (`None`: "remove a counter
    /// from this creature"), from permanents you control or cards you own
    /// elsewhere (rule 118.3) matching the filter, whose zone decides
    /// (`ObjectFilter::attached_self()` for "this"; "a suspended card you
    /// own", 702.62b, in exile), exactly N in
    /// all: a number, or `Amount::X` ("remove X loyalty counters from among
    /// planeswalkers you control", rule 107.3a: the X announced for the
    /// spell or ability). The payment names each object, kind and number
    /// (`AdditionalCost::RemoveCountersOfKind`). (A plain number, as states
    /// saved before it was an `Amount` have it, still reads as `Fixed`.)
    RemoveCountersFrom {
        from: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        counter: Option<CounterKind>,
        #[serde(deserialize_with = "crate::effect::amount_or_number")]
        count: Amount,
        /// "Remove X counters from a [filter]", not "from among": all of
        /// them come from one object, whatever their kinds. Written with
        /// `Cost::remove_counters_from_one`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        one_object: bool,
    },
    /// "Remove any number of [kind] counters from this permanent" (rules
    /// 107.3a / 601.2b / 602.2b: the number is announced as it's activated,
    /// like X, and is `Amount::X` afterwards: "that many").
    RemoveXCounters(CounterKind),
    /// "Put a [kind] counter on this permanent" as a cost.
    PutCounter {
        counter: CounterKind,
        count: u32,
    },
    /// "Exile this permanent" / "exile this card from your graveyard" (the
    /// zone is the one the ability functions from, rule 113.6).
    ExileThis,
    /// "Return this permanent to its owner's hand".
    ReturnThisToHand,
    /// "Put this [permanent] on the bottom of its owner's library" (rules
    /// 118.3, 401.4: its owner's library, whoever controls it).
    PutThisOnBottomOfLibrary,
    /// "Mill N cards" (rules 701.17a, 118.3): unpayable with fewer than N
    /// cards in the library (701.17b).
    Mill(u32),
    /// "Exile the top N cards of your library" (rule 118.3): unpayable with
    /// fewer than N cards in the library; "the exiled card" is what paid
    /// the cost (`Objects::PaidForCost`).
    ExileTopOfLibrary(u32),
    /// "Roll a d`sides`" (rules 118.3, 706.1) in an activated ability's cost:
    /// the ability's X is the result ("[...] X, where X is the result";
    /// `Amount::X`), known once it's activated.
    RollDie {
        sides: u32,
    },
    /// "Unattach [permanent]" (rule 701.3d) as a cost: the Aura or
    /// Equipment matching the filter that is attached to something becomes
    /// unattached; unpayable if none is. "Unattach [this Equipment]" in an
    /// ability it grants is `ObjectFilter::permanent().granting_source()`
    /// (201.5a). Among several ("unattach an Equipment from this creature")
    /// the payment names one (`AdditionalCost::Unattach`). It is what paid
    /// the cost (`Objects::PaidForCost`).
    Unattach(ObjectFilter),
    /// "Tap N untapped [filter] you control": named in the payment
    /// (`AdditionalCost::Tap`), meeting `together` as a whole ("two
    /// untapped creatures you control that share a creature type":
    /// `Together::Share(SharedQuality::CreatureType)`, rules 602.2b,
    /// 205.3m). Written with `Cost::tap_matching` (`.sharing(..)`).
    TapMatching {
        filter: ObjectFilter,
        count: usize,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        together: Vec<crate::target::Together>,
    },
    /// "Return [a / N] [filter] you control to [its / their] owner's hand"
    /// as an activation cost (rules 602.2b, 118.3): exactly `count`
    /// different permanents, each named in the payment
    /// (`AdditionalCost::Return`). Build it with `Cost::return_permanent`
    /// / `Cost::return_permanents`. (Saved before it had a count, it was
    /// the filter alone: one permanent.)
    #[serde(deserialize_with = "return_matching_or_filter")]
    ReturnMatching {
        filter: ObjectFilter,
        count: u32,
    },
    /// "Put [N] [filter cards] into [their owner's] graveyard" as a cost
    /// (rules 118.3, 601.2b, 602.2b; "put a card an opponent owns from exile
    /// into that player's graveyard"): exactly `count` different objects
    /// matching the filter, each named in the payment
    /// (`AdditionalCost::PutIntoGraveyard`) and put into its owner's
    /// graveyard; they're `Objects::PaidForCost` afterwards. Build it with
    /// `Cost::put_into_graveyard`. With `to` `CardDestination::TopOfLibrary`
    /// they go on top of their owners' libraries instead ("put a card from
    /// your hand on top of your library", rules 118.3, 401.4:
    /// `Cost::put_on_top_of_library`), or with
    /// `CardDestination::BottomOfLibraryAnyOrder` on the bottom of them, in
    /// the order the payment names them ("put three cards from your
    /// graveyard on the bottom of your library":
    /// `Cost::put_on_bottom_of_library`); a card already in that zone can't
    /// pay. No other destination is used.
    PutIntoGraveyard {
        filter: ObjectFilter,
        count: u32,
        #[serde(
            default = "crate::ability::graveyard_destination",
            skip_serializing_if = "crate::ability::is_graveyard_destination"
        )]
        to: crate::effect::CardDestination,
    },
    /// "Tap X untapped [filter] you control" (rules 107.3a / 602.2b: X is
    /// announced as it's activated, `Amount::X` afterwards): exactly X
    /// permanents named in the payment (`AdditionalCost::Tap`).
    TapXMatching(ObjectFilter),
    /// "Sacrifice [filter] or pay [mana]": pays with the sacrifice named in
    /// the payment, or with extra mana if none is named.
    SacrificeOrPay {
        filter: ObjectFilter,
        mana: ManaCost,
    },
    /// "Exile N [filter cards from your graveyard] or pay [mana]" (rule
    /// 118.8: an additional cost with a choice): pays with the `count`
    /// objects named in the payment (`AdditionalCost::Exile`, each), or with
    /// the extra mana if none is named.
    ExileOrPay {
        filter: ObjectFilter,
        count: u32,
        mana: ManaCost,
    },
    /// "Tap any number of untapped [filter] you control" (rules 118.3,
    /// 601.2b, 701.26a): the permanents named in one `AdditionalCost::Tap`,
    /// all different, none at all included; they're `Objects::PaidForCost`
    /// ("this spell costs {1} less for each creature tapped this way",
    /// `Ability::CostsLessBy`, 601.2f).
    TapAnyNumber(ObjectFilter),
    /// "Tap any number of untapped [filter] you control with total power N
    /// or greater" (rules 118.3, 602.2b, 701.26a): the permanents named in
    /// one `AdditionalCost::Tap`, all different, whose powers as the cost is
    /// paid add up to at least `power` (only then: what happens to them
    /// afterwards doesn't matter). Unlike crew (702.122), nothing crews.
    TapTotalPower {
        filter: ObjectFilter,
        power: u32,
    },
    /// "Tap an untapped [filter] you control or pay [mana]" (rules 118.8,
    /// 701.26a: an additional cost with a choice): pays with the permanent
    /// named in the payment (`AdditionalCost::Tap`, one), or with the
    /// extra mana if none is named.
    TapOrPay {
        filter: ObjectFilter,
        mana: ManaCost,
    },
    /// Crew N (702.122a): tap other untapped creatures you control with
    /// total power N or more, named in the payment (`AdditionalCost::Tap`).
    Crew(u32),
    /// Saddle N (702.171a): tap other untapped creatures you control with
    /// total power N or more, named in the payment (`AdditionalCost::Tap`).
    Saddle(u32),
    /// "For each mana in this ability's activation cost, you may tap an
    /// untapped creature you control rather than pay that mana" (rule
    /// 602.1e: this changes how the whole mana cost may be paid): creatures
    /// named in `AdditionalCost::Tap` each pay {1} of its generic mana.
    MayTapCreaturesForMana,
    /// "Waterbend [cost]" (rule 701.67a): pay the mana; for each generic
    /// mana in it, an untapped artifact or creature you control named in
    /// `AdditionalCost::Waterbend` may be tapped instead (701.67b: only for
    /// this cost's generic mana). An ability's cost, or a spell's
    /// additional cost (`Ability::AdditionalCost`); `mechanics::waterbend`.
    Waterbend(ManaCost),
    /// "Exile a [filter] you control" as a cost: the object is named in the
    /// payment (`AdditionalCost::Exile`). Rule 607.2q: cards exiled paying
    /// a permanent spell's cost are exiled "with" the permanent it becomes.
    ExileMatching(ObjectFilter),
    /// "Exile a [filter] and pay its mana cost" (rules 602.2b, 601.2f-h):
    /// exiled as `ExileMatching` (the card named in the payment,
    /// `AdditionalCost::Exile`), and that card's mana cost (its front
    /// face's, 712.6a; an {X} in it is 0, 107.3h) is part of the
    /// ability's total cost, which cost changes then change. The card is
    /// "that card" (`Objects::ExiledForCost`).
    ExilePayingItsManaCost(ObjectFilter),
    /// "Pay N life" (rule 119.4: only with at least N life; paying life is
    /// losing it).
    PayLife(u32),
    /// "Have an opponent gain N life" / "have each other player gain N
    /// life" (rules 118.3, 119.3): the payer's opponent gains it. Rule
    /// 119.7: a player who can't gain life makes it unpayable. Gaining it is
    /// an event like any other life gain (119.9), which effects may replace.
    OpponentGainsLife(u32),
    /// "Pay {E}{E}" / "Pay eight {E}" (rule 107.14: remove that many energy
    /// counters from yourself; 118.3: only with at least that many).
    PayEnergy(u32),
    /// "Pay life equal to the number of colors in your commanders' color
    /// identity". Rule 903.4f: that's undefined for a player without a
    /// commander, and a cost that refers to it can't be paid; only a
    /// Commander game has commanders (903.3, `mechanics::partner`).
    PayLifeForCommanderColors,
    /// "Pay X {E}" / "pay an amount of {E} equal to [amount]" (rules 107.14,
    /// 118.3: only with at least that many; 0 can always be paid), the
    /// amount computed as the total cost is determined (601.2f): with
    /// `Amount::X`, the X announced (107.3a, 602.2b); "its mana value" in a
    /// spell's cost is the spell's as it's proposed (202.3).
    PayEnergyAmount(Amount),
    /// "Pay life equal to [amount]" ("pay half your life, rounded up"; rule
    /// 119.4: only with at least that much life, 119.4b: 0 can always be
    /// paid), the amount computed as the cost is paid (601.2f).
    PayLifeAmount(Amount),
    /// "Pay [object]'s mana cost" (rules 118.1, 602.2b: "pay enchanted
    /// creature's mana cost"): added to the ability's mana cost, an {X} in it
    /// being 0 (107.3g); unpayable for an object without one (118.6).
    ManaCostOf(crate::effect::Objects),
    /// "Discard a card at random" (rules 701.9b, 118.3: nobody chooses the
    /// card; it can't be paid with an empty hand).
    DiscardAtRandom,
    /// "Discard N cards at random" (rules 701.9b, 118.3: it can't be paid
    /// with fewer cards in hand).
    DiscardCardsAtRandom(u32),
    /// "Discard X cards at random" (rules 107.3a / 601.2b: X is announced,
    /// `Amount::X` afterwards; 701.9b: nobody chooses the cards; 118.3: X is
    /// no more than the cards in hand).
    DiscardXAtRandom,
    /// "Discard your hand" (rule 701.9a): every card in it; paid even with
    /// none.
    DiscardHand,
    /// "Discard X cards" (rules 107.3a / 602.2b: X is announced as the
    /// ability is activated, `Amount::X` afterwards; 701.9a): exactly X
    /// different cards from the activator's hand, each named in the payment
    /// (`AdditionalCost::Discard`).
    DiscardX,
    /// "Discard X [filter] cards" (rules 107.3a / 601.2b, 701.9a): as
    /// `DiscardX`, each of them a different matching card.
    DiscardXMatching(ObjectFilter),
    /// "Sacrifice X [filter]" (rules 107.3a / 601.2b: X is announced as the
    /// spell is cast or the ability activated, `Amount::X` afterwards;
    /// 701.21a): exactly X different matching permanents you control, each
    /// named in the payment (`AdditionalCost::Sacrifice`); they're
    /// `Objects::PaidForCost`.
    SacrificeX(ObjectFilter),
    /// "Return X [filter] you control to their owner's hand" (rules 107.3a,
    /// 118.3): X as announced, each named with `AdditionalCost::Return`.
    ReturnX(ObjectFilter),
    /// "Sacrifice all [filter] you control" (rules 118.8, 701.21a): every
    /// matching permanent its controller controls, none named in the
    /// payment; they're among the objects that paid the cost
    /// (`Objects::PaidForCost`).
    SacrificeAll(ObjectFilter),
    /// "Pay X life" (rules 107.3a / 601.2b: X is announced as the spell is
    /// cast or the ability activated, `Amount::X` afterwards; 119.4).
    PayXLife,
    /// "Discard this card" (cycling, rule 702.29a; channel): the card with
    /// the ability, from its owner's hand; a cost that can be paid only
    /// there, so the ability works from there (rule 113.6j).
    DiscardThis,
    /// A negative loyalty symbol with an X, "[−X]" (rule 107.7): remove X
    /// loyalty counters, X chosen as the ability is activated (107.3); a
    /// loyalty cost like `Loyalty` (rule 606.4).
    LoyaltyMinusX,
    /// "Behold a [quality] or pay [mana]" (rule 701.4a: reveal a [quality]
    /// card from your hand or choose a [quality] permanent you control):
    /// pays with the card or permanent named in the payment
    /// (`AdditionalCost::Behold`), or with the extra mana if none is named.
    BeholdOrPay {
        filter: ObjectFilter,
        mana: ManaCost,
    },
    /// "Exile this card from your hand" (rules 113.6j / 113.6m: a cost
    /// that moves the card out of the hand, so the ability works only
    /// there). The card in exile is among the objects that paid the cost
    /// (`Objects::LastSacrificed`, "this card" afterwards, rule 400.7).
    ExileThisFromHand,
    /// "Reveal this card from your hand" (rule 702.49a), or from the
    /// command zone where the ability works (702.49d): it stays revealed
    /// until the ability leaves the stack (702.49b; 701.20a).
    RevealThis,
    /// "Blight N" (rule 701.68a): put N -1/-1 counters on a creature you
    /// control, named in the payment (`AdditionalCost::Blight`).
    Blight(u32),
    /// "Behold [N] [quality] [and exile it]" (rule 701.4a: reveal a
    /// [quality] card from your hand or choose a [quality] permanent you
    /// control), `count` different objects named in the payment
    /// (`AdditionalCost::Behold`, one each); with `exile`, they're exiled
    /// "with" the spell (rule 607.2a: its linked "the exiled card"; 607.2q:
    /// kept by the permanent it becomes).
    Behold {
        filter: ObjectFilter,
        count: u32,
        exile: bool,
    },
    /// "Exile any number of [filter cards from your graveyard] [with ...]"
    /// (rules 118.3, 602.2b), from among cards in your graveyard and
    /// permanents you control that match the filter (craft's materials,
    /// 702.167a): the cards named in the payment
    /// (`AdditionalCost::Exile`, one each), all different, meeting
    /// `together` as a whole; the effect refers to them as
    /// `Objects::ExiledForCost`.
    ExileAnyNumber {
        filter: ObjectFilter,
        together: Vec<crate::target::Together>,
    },
    /// "Exert [this permanent]" (rules 701.43a-c): as the cost is paid, it
    /// won't untap during its controller's next untap step. It can be paid
    /// while the permanent is tapped or already exerted (701.43b), only by
    /// a permanent (701.43c).
    ExertThis,
    /// "Sacrifice one or more [filter]" (rules 701.21a, 118.3): the
    /// permanents the payment names (`AdditionalCost::Sacrifice`), at least
    /// `min` (computed and locked in as the total cost is determined, 601.2f),
    /// meeting `together` as a whole ("sacrifice three artifact
    /// tokens with different names": `Cost::sacrifice_permanents` with
    /// `Together::DifferentNames`, rule 201.2c); they're
    /// `Objects::PaidForCost` ("for each artifact sacrificed this way").
    SacrificeAnyNumber {
        filter: ObjectFilter,
        #[serde(deserialize_with = "crate::effect::amount_or_number")]
        min: Amount,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        together: Vec<crate::target::Together>,
    },
    /// "As an additional cost to cast this spell, choose [filter]" (rules
    /// 601.2b, 118.8): one matching object named in the payment
    /// (`AdditionalCost::Choose`); nothing happens to it, and the spell
    /// refers to it as `Objects::ChosenForCost`.
    ChooseObject(ObjectFilter),
    /// "[You may] choose a creature type and [cost involving that type]"
    /// (rule 601.2b): the type is named in the payment
    /// (`AdditionalCost::CreatureType`) and is the spell's chosen type
    /// (`ObjectFilter::chosen_type`) for its other costs and as it
    /// resolves.
    ChooseCreatureType,
    /// "Blight X" as an additional cost (rules 701.68a, 107.3a: X is chosen
    /// as the spell is cast, `Amount::X` afterwards), X no greater than
    /// `max` ("X can't be greater than the greatest toughness among
    /// creatures you control").
    BlightX {
        max: Amount,
    },
    /// "Choose a number between `min` and `max`" as an additional cost (rule
    /// 601.2b: announced as the spell is cast or the ability activated): the
    /// number is announced as X, and is `Amount::X` afterwards.
    ChooseX {
        min: u32,
        max: u32,
    },
    /// "Discard a [filter] card or pay [mana]" (rules 701.9a, 118.8): pays
    /// with the card named in the payment (`AdditionalCost::Discard`), or
    /// with the extra mana if none is named.
    DiscardOrPay {
        filter: ObjectFilter,
        mana: ManaCost,
    },
    /// "Pay N life or pay [mana]" (rules 119.4, 118.8): pays the life when
    /// the payment says so (`AdditionalCost::PayLife`), else the extra mana.
    LifeOrPay {
        life: u32,
        mana: ManaCost,
    },
    /// "Discard a [filter] card or pay N life" (rules 701.9a, 119.4,
    /// 118.8: a cost with a choice): pays with the card named in the
    /// payment (`AdditionalCost::Discard`) or with the life when the payment
    /// says so (`AdditionalCost::PayLife`), one of the two.
    DiscardOrLife {
        filter: ObjectFilter,
        life: u32,
    },
    /// "Sacrifice a [filter] or discard a [filter] card" (rules 701.21a,
    /// 701.9a): pays with the one permanent or card named in the payment
    /// (`AdditionalCost::Sacrifice` or `AdditionalCost::Discard`).
    SacrificeOrDiscard {
        sacrifice: ObjectFilter,
        discard: ObjectFilter,
    },
    /// "Blight N or pay [mana]" (rules 701.68a, 118.8): pays with the
    /// creature named in the payment (`AdditionalCost::Blight`), or with the
    /// extra mana if none is named.
    BlightOrPay {
        count: u32,
        mana: ManaCost,
    },
    /// "Forage" (rule 701.61a: exile three cards from your graveyard or
    /// sacrifice a Food, the payer's choice): the three cards named in the
    /// payment (`AdditionalCost::Exile`, each) or the Food
    /// (`AdditionalCost::Sacrifice`). Paying it is foraging
    /// (`GameEvent::Foraged`); `mechanics::forage`.
    Forage,
    /// "As an additional cost to cast this spell, forage or pay [mana]"
    /// (rules 701.61a, 118.8): pays by foraging when three cards or a Food
    /// are named in the payment, else with the extra mana.
    ForageOrPay {
        mana: ManaCost,
    },
    /// "Collect evidence N" (rule 701.59a: exile any number of cards from
    /// your graveyard with total mana value N or greater): the cards named
    /// in the payment's `AdditionalCost::CollectEvidence` (one entry per
    /// such cost, in order), N computed as the total cost is determined
    /// (601.2f: "where X is the total mana value of the permanents this
    /// spell targets", with the chosen targets) and locked then. 701.59b:
    /// it can't be paid without enough mana value there. Paying it is
    /// collecting evidence (`GameEvent::CollectedEvidence`); the cards
    /// are `Objects::PaidForCost` and exiled "with" the source (607.2a,
    /// 607.2q); `mechanics::collect_evidence`.
    CollectEvidence(Amount),
    /// A cost with several options, of which the payer pays one ("sacrifice
    /// a creature, discard a card, or pay 4 life"; rules 118.8, 601.2b,
    /// 602.2b: the choice is made as the costs are determined). The payment
    /// names the option (`AdditionalCost::OneOf`), which is then paid like
    /// that cost alone; a mana option adds to the mana paid.
    OneOf(Vec<Cost>),
    /// "Untap N tapped [filter]" (rules 602.2b, 701.26b): N different
    /// tapped permanents matching the filter, which says whose they are
    /// ("creatures you control", "a tapped land an opponent controls"), named
    /// in the payment (`AdditionalCost::Untap`), become untapped; they're
    /// `Objects::PermanentsPaidForCost`. Unlike
    /// {Q} (107.6), a creature's summoning sickness doesn't matter.
    UntapMatching {
        filter: ObjectFilter,
        count: usize,
    },
}

/// The default destination of `Cost::PutIntoGraveyard` (saves from before
/// it had one).
pub(crate) fn graveyard_destination() -> crate::effect::CardDestination {
    crate::effect::CardDestination::Graveyard
}

pub(crate) fn is_graveyard_destination(to: &crate::effect::CardDestination) -> bool {
    *to == crate::effect::CardDestination::Graveyard
}

impl Cost {
    /// "Remove N [kind] counters from [among] [filter]" (rule 122.1), of any
    /// kinds with `None`.
    pub fn remove_counters_from(
        from: ObjectFilter,
        counter: impl Into<Option<CounterKind>>,
        count: impl Into<Amount>,
    ) -> Cost {
        Cost::RemoveCountersFrom {
            from,
            counter: counter.into(),
            count: count.into(),
            one_object: false,
        }
    }
    /// "Remove N [kind] counters from a [filter]" (rule 122.1), of any kinds
    /// with `None`: all of them from the same object.
    pub fn remove_counters_from_one(
        from: ObjectFilter,
        counter: impl Into<Option<CounterKind>>,
        count: impl Into<Amount>,
    ) -> Cost {
        Cost::RemoveCountersFrom {
            from,
            counter: counter.into(),
            count: count.into(),
            one_object: true,
        }
    }
    /// "Exile N [filter cards from your graveyard]" (rules 118.3, 602.2b):
    /// exactly `count` different matching cards named in the payment
    /// (`AdditionalCost::Exile`, one each), `Objects::ExiledForCost`
    /// afterwards.
    pub fn exile_cards(filter: ObjectFilter, count: u32) -> Cost {
        let n = Amount::Fixed(count.min(i32::MAX as u32) as i32);
        Cost::ExileAnyNumber {
            filter,
            together: vec![
                crate::target::Together::AtLeast(n.clone()),
                crate::target::Together::AtMost(n),
            ],
        }
    }

    /// "Sacrifice N [filter permanents] [with ...]" (rules 118.3, 701.21a):
    /// exactly `count` different matching permanents named in the payment
    /// (`AdditionalCost::Sacrifice`, one each), meeting `together` as a
    /// whole too ("with different names": `Together::DifferentNames`).
    /// "Return a [filter] you control to its owner's hand"
    /// (`Cost::ReturnMatching`).
    pub fn return_permanent(filter: ObjectFilter) -> Cost {
        Cost::ReturnMatching { filter, count: 1 }
    }

    /// "Return N [filter] you control to their owner's hand"
    /// (`Cost::ReturnMatching`, rule 602.2b).
    pub fn return_permanents(filter: ObjectFilter, count: u32) -> Cost {
        Cost::ReturnMatching { filter, count }
    }

    /// "Put N [filter cards] into [their owner's] graveyard" as a cost
    /// (`Cost::PutIntoGraveyard`, rules 118.3, 602.2b).
    pub fn put_into_graveyard(filter: ObjectFilter, count: u32) -> Cost {
        Cost::PutIntoGraveyard {
            filter,
            count,
            to: crate::effect::CardDestination::Graveyard,
        }
    }

    /// "Tap N untapped [filter] you control" (`Cost::TapMatching`).
    pub fn tap_matching(filter: ObjectFilter, count: usize) -> Cost {
        Cost::TapMatching {
            filter,
            count,
            together: vec![],
        }
    }

    /// The tapped permanents, as a whole, must meet `together` ("that
    /// share a creature type", rule 602.2b): on `Cost::TapMatching`.
    pub fn sharing(mut self, quality: crate::target::SharedQuality) -> Cost {
        if let Cost::TapMatching { together, .. } = &mut self {
            together.push(crate::target::Together::Share(quality));
        }
        self
    }

    /// "Put N [filter cards] on top of your library" as a cost (rules
    /// 118.3, 401.4, 602.2b): `Cost::PutIntoGraveyard` to the top of each
    /// card's owner's library.
    pub fn put_on_top_of_library(filter: ObjectFilter, count: u32) -> Cost {
        Cost::PutIntoGraveyard {
            filter,
            count,
            to: crate::effect::CardDestination::TopOfLibrary,
        }
    }

    /// "Put N [filter cards] on the bottom of your library" as a cost (rules
    /// 118.3, 401.4, 602.2b): `Cost::PutIntoGraveyard` to the bottom of each
    /// card's owner's library.
    pub fn put_on_bottom_of_library(filter: ObjectFilter, count: u32) -> Cost {
        Cost::PutIntoGraveyard {
            filter,
            count,
            to: crate::effect::CardDestination::BottomOfLibraryAnyOrder,
        }
    }

    /// "Sacrifice [count] [filter] [that ...]" (rules 118.3, 701.21a); a
    /// computed `count` ("half the lands you control, rounded up") is
    /// locked in as the total cost is determined (601.2f).
    pub fn sacrifice_permanents(
        filter: ObjectFilter,
        count: impl Into<Amount>,
        together: Vec<crate::target::Together>,
    ) -> Cost {
        let count = count.into();
        let mut all = vec![crate::target::Together::AtMost(count.clone())];
        all.extend(together);
        Cost::SacrificeAnyNumber {
            filter,
            min: count,
            together: all,
        }
    }

    /// "Discard [count] [filter] cards [that ...]" (rules 118.3, 701.9a):
    /// `Cost::DiscardCards`.
    pub fn discard_cards(
        filter: ObjectFilter,
        count: u32,
        together: Vec<crate::target::Together>,
    ) -> Cost {
        Cost::DiscardCards {
            filter,
            count,
            together,
        }
    }
    /// "Reveal [count] [filter] cards from your hand [that ...]" (rules
    /// 118.3, 701.20a): `Cost::RevealCards`.
    pub fn reveal_cards(
        filter: ObjectFilter,
        count: u32,
        together: Vec<crate::target::Together>,
    ) -> Cost {
        Cost::RevealCards {
            filter,
            count: Amount::Fixed(count as i32),
            together,
        }
    }
    /// "Reveal X [filter] cards from your hand" (rules 107.3a, 701.20a):
    /// `Cost::RevealCards` counting the X announced.
    pub fn reveal_x_cards(filter: ObjectFilter) -> Cost {
        Cost::RevealCards {
            filter,
            count: Amount::X,
            together: vec![],
        }
    }
    /// "Sacrifice one or more [filter]" (`Cost::SacrificeAnyNumber`), at
    /// least `min`.
    pub fn sacrifice_any_number(filter: ObjectFilter, min: u32) -> Cost {
        Cost::SacrificeAnyNumber {
            filter,
            min: Amount::Fixed(min.min(i32::MAX as u32) as i32),
            together: vec![],
        }
    }

    /// Rules 508.1j / 509.1f: the creatures being declared as this cost to
    /// attack or block is paid count as declared this combat
    /// (`Predicate::DeclaredThisCombat`).
    pub(crate) fn bind_declared(&mut self, declared: &[crate::ids::ObjectId]) {
        crate::walk::each_predicate(self, &mut |p| {
            if let crate::target::Predicate::DeclaredThisCombat(now) = p {
                *now = declared.to_vec();
            }
        });
    }

    /// Rule 201.5a: the object named in the costs of an ability `granter`
    /// granted ("Tap [this Equipment]") is `granter`.
    pub(crate) fn name_granter(&mut self, granter: crate::ids::ObjectId) {
        use crate::target::{Predicate, SourceRelation};
        crate::walk::each_predicate(self, &mut |p| {
            if *p == Predicate::Source(SourceRelation::Granter) {
                *p = Predicate::ObjectIn(vec![granter]);
            }
        });
    }

    /// Rules 107.3a / 602.2b: a cost naming X ("sacrifice a creature you
    /// control with mana value X") is paid with the X announced as the
    /// ability is activated: its restriction reads `x` from then on.
    pub fn fix_x(&mut self, x: u32) {
        crate::walk::each_amount(self, &mut |a| {
            if *a == Amount::X {
                *a = Amount::Fixed(x as i32);
            }
        });
    }

    /// Rule 107.3a: whether this cost's restriction names X, so the X is
    /// announced before it's paid (or restricts X itself, `ChooseX`).
    pub fn names_x(&self) -> bool {
        if let Cost::ChooseX { .. } = self {
            return true;
        }
        let mut fixed = self.clone();
        fixed.fix_x(0);
        fixed != *self
    }

    /// Rules 118.3 / 602.2b: whether the object with the ability is what
    /// pays this cost (it taps, is sacrificed, loses counters, ...), so it
    /// can't be paid once that object is gone.
    pub(crate) fn is_paid_by_its_source(&self) -> bool {
        matches!(
            self,
            Cost::Tap
                | Cost::Untap
                | Cost::SacrificeThis
                | Cost::Loyalty(_)
                | Cost::LoyaltyMinusX
                | Cost::RevealChosenCreatureType
                | Cost::RevealChosenPlayer
                | Cost::RemoveCounters { .. }
                | Cost::RemoveXCounters(_)
                | Cost::PutCounter { .. }
                | Cost::ExileThis
                | Cost::ReturnThisToHand
                | Cost::PutThisOnBottomOfLibrary
                | Cost::DiscardThis
                | Cost::ExileThisFromHand
                | Cost::RevealThis
                | Cost::ExertThis
        )
    }

    /// Whether paying it takes the object with the ability from where it is.
    pub(crate) fn takes_its_source(&self) -> bool {
        matches!(
            self,
            Cost::SacrificeThis
                | Cost::ExileThis
                | Cost::ReturnThisToHand
                | Cost::PutThisOnBottomOfLibrary
                | Cost::DiscardThis
                | Cost::ExileThisFromHand
        )
    }

    /// Rules 107.3 / 107.4: this cost has {X} in it ("an ability with {X} in
    /// its activation cost"): the symbol, in mana.
    pub(crate) fn has_x_symbol(&self) -> bool {
        matches!(self, Cost::Mana(m) | Cost::Waterbend(m) if m.x_count() > 0)
    }

    /// Rules 107.3a / 601.2b / 602.2b: paying this cost needs a value for
    /// X, announced before costs are paid: an X in its mana ("waterbend
    /// {X}"), an amount that is X ("discard X cards", "pay X life",
    /// "sacrifice X creatures", "remove X counters", "blight X", "-X"), or
    /// a restriction naming X (`names_x`).
    pub fn has_x(&self) -> bool {
        self.has_x_symbol()
            || matches!(
                self,
                Cost::LoyaltyMinusX
                    | Cost::RemoveXCounters(_)
                    | Cost::TapXMatching(_)
                    | Cost::DiscardX
                    | Cost::DiscardXMatching(_)
                    | Cost::DiscardXAtRandom
                    | Cost::SacrificeX(_)
                    | Cost::ReturnX(_)
                    | Cost::PayXLife
                    | Cost::BlightX { .. }
                    | Cost::ChooseX { .. }
            )
            || self.names_x()
    }
}
