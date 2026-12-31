//! Abilities (rule 113): keywords, activated, triggered, static and spell
//! abilities. Rule 113.2: an ability can affect its own object, others, or
//! players; 113.2d: it generates one-shot effects or continuous effects
//! (some of them replacement or prevention effects, `StaticAbility::Replace`
//! and `StaticAbility::Prevent`).
//!
//! Rules embodied here:
//! - 113.1: an ability is a characteristic of an object (113.1a), something
//!   a player has (113.1b, the "you have ..." statics), or an activated or
//!   triggered ability on the stack (113.1c, `StackEntry`).
//! - 113.3a: a spell ability is the text of an instant or sorcery, followed as
//!   instructions when it resolves (`SpellAbility`).
//! - 113.3b / 602.1 / 602.1a: an activated ability is "[Cost]: [Effect]", paid
//!   by whoever activates it (`ActivatedAbility`).
//! - 113.3c / 603.1: a triggered ability is a trigger condition and an effect
//!   (`TriggeredAbility`); 603.4: with an optional intervening "if".
//! - 113.3d / 604.1 / 604.2: static abilities are statements that are simply
//!   true while the permanent is on the battlefield (`StaticAbility`);
//!   603.6d / 614.1c-d: "enters tapped" and "enters with counters" are static
//!   abilities that work as replacement effects.
//! - 113.4 / 605.1a: a mana ability is an activated ability with no target that
//!   could add mana (`mana_ability`); 605.5a: an ability with a target is never
//!   a mana ability, and 605.5b: a spell never is.
//! - 702.1 / 702.1a: keyword abilities stand for longer rules text (`Keyword`);
//!   the engine implements each keyword where its rule says: deathtouch 702.2,
//!   defender 702.3, double strike 702.4, first strike 702.7, flash 702.8,
//!   flying 702.9, haste 702.10, hexproof 702.11, indestructible 702.12,
//!   lifelink 702.15, reach 702.17, trample 702.19, vigilance 702.20, menace
//!   702.111, kicker 702.33, intimidate 702.13, landwalk 702.14, shroud
//!   702.18, fear 702.36. Rules 702.2f, 702.3c, 702.4e, 702.7d, 702.8b,
//!   702.9c, 702.10d, 702.11h, 702.12c, 702.13c, 702.14e, 702.15f, 702.17c,
//!   702.18b, 702.19g, 702.20c, 702.36c, 702.51d, 702.66c, 702.80d, 702.126c,
//!   702.90f, 702.111c:
//!   multiple instances of
//!   these keywords are redundant, which is why `has_keyword` is a yes/no
//!   question. 702.2a, 702.3a, 702.4a, 702.7a, 702.10a, 702.11a, 702.12a,
//!   702.15a, 702.17a, 702.19a, 702.20a, 702.80a, 702.90a: these are static
//!   abilities;
//!   702.9a, 702.13a, 702.14b, 702.36a, 702.111a: flying, intimidate,
//!   landwalk, fear and menace are evasion abilities (checked as blockers
//!   are declared, rule 509.1b). Keywords with builders or variants of
//!   their own: 702.21 ward, 702.29 cycling (702.29b: the ability exists in
//!   every zone, it's just activated from the hand; 702.29f: typecycling is
//!   cycling), 702.34 flashback, 702.41 affinity, 702.73 changeling, 702.79
//!   persist, 702.80 wither, 702.90 infect, 702.93 undying, 702.108 prowess
//!   (702.108b: each instance is its own triggered ability), 702.122 crew,
//!   702.170 plot, 702.177 exhaust (`Ability::exhaust`), 702.61 split
//!   second.
//! - 118.1: a cost is what must be paid to take an action (`Cost`); 118.8 /
//!   118.8b / 118.8d: kicker is an optional additional cost that doesn't change
//!   the mana cost (`Ability::Kicker`).

use crate::effect::{Amount, Condition, Effect};
use crate::event::{EventFilter, EventKind, EventPredicate};
use crate::mana::{ManaCost, ManaType};
use crate::object::CounterKind;
use crate::target::{FilterZone, ObjectFilter, TargetSpec};
use serde::{Deserialize, Serialize};

/// Keyword abilities (rule 702) that are pure rules-engine flags.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum Keyword {
    Deathtouch,
    Defender,
    DoubleStrike,
    FirstStrike,
    Flash,
    Flying,
    Haste,
    Hexproof,
    Indestructible,
    Lifelink,
    Menace,
    Reach,
    Trample,
    /// Trample over planeswalkers (rule 702.19c): trample, and against a
    /// planeswalker, once damage equal to its loyalty is assigned to it, the
    /// rest may be assigned to its controller too; 702.19e: to the defending
    /// player if that planeswalker was removed from combat.
    TrampleOverPlaneswalkers,
    Vigilance,
    /// Rule 702.73a: this object is every creature type.
    Changeling,
    /// Rule 702.18a: can't be the target of spells or abilities.
    Shroud,
    /// Rule 702.13b: can't be blocked except by artifact creatures and/or
    /// creatures that share a color with it.
    Intimidate,
    /// Rule 702.36b: can't be blocked except by artifact and/or black
    /// creatures.
    Fear,
    /// Rule 702.80a: damage this deals to creatures is -1/-1 counters.
    Wither,
    /// Rules 702.90b-c: damage this deals to players is poison counters,
    /// to creatures -1/-1 counters.
    Infect,
    /// Rule 702.51a: creatures tapped while casting this spell pay for {1}
    /// or one mana of their color (`AdditionalCost::Convoke`).
    Convoke,
    /// Rule 702.66a: cards exiled from the graveyard while casting this
    /// spell pay for {1} each (`AdditionalCost::Delve`).
    Delve,
    /// Rule 702.126a: artifacts tapped while casting this spell pay for {1}
    /// each (`AdditionalCost::Improvise`), once its total cost is
    /// determined (702.126b).
    Improvise,
    /// Rule 702.132a: another player may pay for the generic mana in this
    /// spell's total cost (`mechanics::assist`).
    Assist,
    /// Landwalk (rule 702.14c): can't be blocked as long as the defending
    /// player controls a land of that basic land type.
    Plainswalk,
    Islandwalk,
    Swampwalk,
    Mountainwalk,
    Forestwalk,
    /// Rule 702.61a: as long as this spell is on the stack, players can't
    /// cast other spells or activate abilities that aren't mana abilities.
    SplitSecond,
    /// Paradigm (rule 702.192a): two spell abilities of an instant or
    /// sorcery, followed as it resolves after its other instructions: the
    /// first time a spell its controller controls with its name resolves
    /// this game, a delayed triggered ability that creates a copy of it in
    /// exile at each of their precombat main phases, which they may cast
    /// without paying its mana cost; and "Exile this spell"
    /// (`mechanics::paradigm`).
    Paradigm,
    /// Epic (rule 702.50a): two spell abilities of an instant or sorcery,
    /// followed as it resolves after its other instructions: "For the rest
    /// of the game, you can't cast spells", and a delayed triggered ability
    /// that copies the spell, except for its epic ability, at the beginning
    /// of each of their upkeeps (`mechanics::epic`).
    Epic,
    /// Banding (rule 702.22a): attacks in a band, and its controller
    /// assigns the combat damage of what it blocks or is blocked by
    /// (`mechanics::banding`).
    Banding,
    /// Decayed (rule 702.147a): "This creature can't block" and "When this
    /// creature attacks, sacrifice it at end of combat" (`mechanics::decayed`:
    /// the layer system gives an object with it the triggered ability).
    Decayed,
    /// Start your engines! (rule 702.179a): a player who controls a
    /// permanent with it and has no speed gets speed 1, a state-based
    /// action (704.5aa; `mechanics::speed`).
    StartYourEngines,
    /// Compleated (rule 702.150a): if this permanent would enter with one
    /// or more loyalty counters and the player who cast it paid life for
    /// any of its Phyrexian mana symbols, it enters with two fewer for each
    /// of those symbols (`mechanics::compleated`).
    Compleated,
    /// Rebound (rule 702.88a): an instant or sorcery spell with it, cast
    /// from its controller's hand, is exiled as it resolves, and they may
    /// cast it from exile without paying its mana cost at the beginning of
    /// their next upkeep (`mechanics::rebound`).
    Rebound,
    /// Jump-start (rule 702.133a): its owner may cast this instant or
    /// sorcery card from their graveyard by discarding a card in addition
    /// to its other costs; cast that way, it's exiled whenever it would
    /// leave the stack (`mechanics::jump_start`).
    JumpStart,
    /// Aftermath (rule 702.127a), on a split card's half: that half may be
    /// cast from its owner's graveyard and from no other zone, and cast
    /// from a graveyard it's exiled whenever it would leave the stack
    /// (`mechanics::aftermath`).
    Aftermath,
    /// Enlist (rule 702.154a): an optional cost to attack (702.154b,
    /// 508.1g), tapping a nonattacking creature, and the linked "when you
    /// do" triggered ability that adds its power to this creature's
    /// (`mechanics::enlist`). Each instance works on its own (702.154d).
    Enlist,
    /// Read ahead (rule 702.155a): as this Saga enters, its controller
    /// chooses a number from one to its final chapter number and it enters
    /// with that many lore counters (702.155b, 715.3b); the turn it entered,
    /// a chapter ability triggers only if it has exactly that chapter's
    /// number of lore counters (`mechanics::read_ahead`).
    ReadAhead,
    /// Daybound (rule 702.145b): on a transforming card's front face; it
    /// transforms as it becomes night, enters transformed at night, and
    /// can't transform otherwise (`mechanics::day_night`).
    Daybound,
    /// Nightbound (rule 702.145e): on the back face; it transforms as it
    /// becomes day, and can't transform otherwise (`mechanics::day_night`).
    Nightbound,
    /// Phasing (rule 702.26a): during its controller's untap step, before
    /// they untap anything, it phases out if it's phased in (what phased
    /// out under their control phases in at the same time,
    /// `mechanics::phasing`).
    Phasing,
    /// Devoid (rule 702.114a): a characteristic-defining ability, "This
    /// object is colorless", which functions everywhere, even outside the
    /// game (`mechanics::devoid`: the definition has no colors).
    Devoid,
    /// Fuse (rule 702.102a), on a split card: cast from its owner's hand,
    /// both halves may be cast as one fused split spell
    /// (`CastSpell.fused`, `mechanics::fuse`).
    Fuse,
    /// Cipher (rule 702.99a): an instant or sorcery whose card may be
    /// exiled encoded on a creature its controller controls as it resolves
    /// (`mechanics::cipher`).
    Cipher,
    /// Shadow (rule 702.28a), an evasion ability: a creature with shadow
    /// can't be blocked by creatures without shadow, and a creature without
    /// shadow can't be blocked by creatures with shadow (702.28b; checked as
    /// blockers are declared, 509.1b; `mechanics::shadow`).
    Shadow,
    /// Horsemanship (rule 702.31a), an evasion ability: a creature with
    /// horsemanship can't be blocked by creatures without horsemanship
    /// (702.31b; checked as blockers are declared, 509.1b;
    /// `mechanics::horsemanship`).
    Horsemanship,
    /// Partner and partner—[text] (rules 702.124h-i): only Commander deck
    /// construction uses it (702.124a), but an effect may ask whether an
    /// object has it (702.124n; `mechanics::partner`).
    Partner,
    /// Choose a Background (rule 702.124k), likewise. Not "partner"
    /// (702.124n).
    ChooseABackground,
    /// Doctor's companion (rule 702.124m), likewise.
    DoctorsCompanion,
}

impl Keyword {
    /// Rule 122.1b: the keyword a keyword counter ("a flying counter")
    /// grants, by the counter's name. The rule's others, exalted and the variants
    /// of hexproof, are abilities of their own
    /// ([`Ability::from_counter_name`]).
    pub fn from_counter_name(name: &str) -> Option<Keyword> {
        Some(match name {
            "flying" => Keyword::Flying,
            "first strike" => Keyword::FirstStrike,
            "double strike" => Keyword::DoubleStrike,
            "deathtouch" => Keyword::Deathtouch,
            "phasing" => Keyword::Phasing,
            "decayed" => Keyword::Decayed,
            "haste" => Keyword::Haste,
            "hexproof" => Keyword::Hexproof,
            "indestructible" => Keyword::Indestructible,
            "lifelink" => Keyword::Lifelink,
            "menace" => Keyword::Menace,
            "reach" => Keyword::Reach,
            "shadow" => Keyword::Shadow,
            "trample" => Keyword::Trample,
            "vigilance" => Keyword::Vigilance,
            _ => return None,
        })
    }

    /// Rule 702.14a: the land type a landwalk ability names.
    pub fn landwalk_type(self) -> Option<&'static str> {
        Some(match self {
            Keyword::Plainswalk => "Plains",
            Keyword::Islandwalk => "Island",
            Keyword::Swampwalk => "Swamp",
            Keyword::Mountainwalk => "Mountain",
            Keyword::Forestwalk => "Forest",
            _ => return None,
        })
    }
}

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
    fn station_only() -> Vec<TapCost> {
        vec![TapCost::Station]
    }
}

/// `true`, as a serde default.
fn yes() -> bool {
    true
}

fn one() -> u32 {
    1
}

fn is_one(n: &u32) -> bool {
    *n == 1
}

fn is_yes(b: &bool) -> bool {
    *b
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

/// Which player an event is about, relative to the ability's controller.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
#[walk(node = who)]
pub enum Who {
    You,
    Opponent,
    Any,
    /// "Target player" of the spell or ability granting this ability to a
    /// player (`Effect::GrantPlayerAbilities`, rule 115.1: the target chosen
    /// for it), by its index among the targets; bound to `Player` as the
    /// ability is granted, and matching no one unbound.
    TargetPlayer(usize),
    /// A specific player (a `TargetPlayer` once bound).
    Player(crate::ids::PlayerId),
    /// "Enchanted player" (rules 303.4e, 702.5d): the player the ability's
    /// source, an Aura with enchant player, is attached to; read as the
    /// source is now (`Who::for_source`), matching no one while it's
    /// attached to no player.
    EnchantedPlayer,
}

impl Who {
    /// This `Who` for an ability of `source`: "enchanted player" bound to
    /// the player `source` is attached to (rule 303.4e), if any; every
    /// other `Who` as it is.
    pub(crate) fn for_source(
        self,
        s: &crate::state::GameState,
        source: crate::ids::ObjectId,
    ) -> Who {
        match self {
            Who::EnchantedPlayer => s
                .object(source)
                .and_then(|o| o.attached_to_player)
                .map_or(Who::EnchantedPlayer, Who::Player),
            other => other,
        }
    }
}

/// How much of each damage event a static prevention effect prevents.
#[derive(
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum PreventionAmount {
    /// "Prevent that damage" (rule 615.1a).
    #[default]
    All,
    /// "Prevent N of that damage" (rule 615.10: N of each damage event),
    /// N computed for this ability's controller with its source as "this"
    /// as the damage would be dealt ("X, where X is the number of
    /// creatures you control").
    N(Amount),
    /// "If [a source] would deal N or less damage to [it], prevent that
    /// damage" (rule 615.1a): all of a damage event of at most N, none of a
    /// greater one; N computed as for `N`.
    AllIfAtMost(Amount),
    /// "Prevent all but N of that damage".
    AllBut(u32),
    /// "Prevent half that damage, rounded up" (rules 615.1a, 107.1a: half
    /// of each damage event, rounded up).
    HalfRoundedUp,
    /// "For each 1 damage that would be dealt to [it], if it has a [kind]
    /// counter on it, remove a [kind] counter from it and prevent that 1
    /// damage" (rule 615.1a): as much as the damaged permanent has such
    /// counters, removing one for each 1 prevented (none when the damage
    /// can't be prevented, 615.12).
    OnePerCounter(CounterKind),
    /// "If [a source] would deal damage to you and/or one or more
    /// [permanents you control], prevent N of that damage" (rules 615.10,
    /// 615.7): N of all the damage each source would deal at the same time
    /// to the players and permanents the ability protects together, not N
    /// of each recipient's; when that source's damage to two or more of
    /// them is more than N, the ability's controller divides the N among
    /// them before the damage is dealt
    /// (`Decision::PreventionDivisionChoice`), else it goes to the damage
    /// in the order it's dealt. N is computed as for `N`.
    NPerSource(Amount),
    /// "You may prevent [amount] of that damage" (rules 615.1, 616.1): the
    /// ability's controller chooses, as each damage event it applies to
    /// would be dealt, whether it applies to it
    /// (`Decision::OptionalPreventionChoice`): for each source and each
    /// player or permanent separately (Battletide Alchemist's ruling).
    Optional(Box<PreventionAmount>),
}

impl PreventionAmount {
    pub fn is_all(&self) -> bool {
        *self == PreventionAmount::All
    }

    /// "You may prevent ...": this amount, which the ability's controller
    /// chooses whether to apply to each damage event.
    pub fn optional(self) -> PreventionAmount {
        PreventionAmount::Optional(Box::new(self))
    }

    /// Whether it's optional ("you may prevent"), and the amount it
    /// prevents when it applies.
    pub fn unwrapped(&self) -> (bool, &PreventionAmount) {
        match self {
            PreventionAmount::Optional(inner) => (true, inner.unwrapped().1),
            other => (false, other),
        }
    }
}

impl Who {
    /// The serde default for fields added after data was written.
    pub fn any() -> Who {
        Who::Any
    }
    pub fn is_any(&self) -> bool {
        *self == Who::Any
    }
    /// The serde default for "you" fields added after data was written.
    pub fn you() -> Who {
        Who::You
    }
    pub fn is_you(&self) -> bool {
        *self == Who::You
    }
}

/// What a damage trigger looks for the damage to be dealt to.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum DamageRecipient {
    /// A player (whose relation to the controller is `Who`).
    Player(Who),
    /// Anything (a player, creature, planeswalker or battle).
    Anything,
    /// A creature: the creature dealt damage is the extra object (not the
    /// source).
    Creature,
}

/// Events a triggered ability can trigger on (rule 603). "This" is a filter
/// that only matches the source (`ObjectFilter::attached_self`). The effect
/// names what the event was about: the object is `Objects::Triggering` ("it",
/// "that creature"), the player `PlayerRef::Triggering`, and another object of
/// the same event `Objects::TriggeringOther`.
///
/// A trigger event is an event pattern, `Trigger::On` (rule 603.2); the
/// builders (`Trigger::dies`, `Trigger::casts`, ...) spell the usual ones.
/// The other variants are triggers that aren't a match of one event:
/// combat triggers that trigger per creature pair, state triggers,
/// modifiers and alternatives.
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
pub enum Trigger {
    /// "Whenever [event]" (rule 603.2: the ability triggers each time an event
    /// matching the pattern happens; 603.2c: once per event, or once for each
    /// object it matches of an event about several, 508.3a). What it is about
    /// is listed with each `GameEvent` kind.
    On(EventFilter),
    /// "Whenever [filter] attacks and isn't blocked" (rules 508.3f,
    /// 509.3g): triggers once blockers are declared, for each matching
    /// attacking creature no creature was declared to block. The attacker
    /// is the extra object, the defending player the extra player.
    AttacksAndIsntBlocked(ObjectFilter),
    /// "Whenever [filter] blocks" (rule 509.3a: once each combat, the
    /// blocker is the extra object) or, with `each_creature`, "whenever
    /// [filter] blocks a creature" (509.3b: once for each creature it
    /// blocks, that attacker is the extra object, and the blocker the one
    /// after it). Only declared blockers
    /// trigger it, not creatures put onto the battlefield blocking (509.4).
    /// `blocked`: "blocks a creature with [quality]" (509.3b, 509.3f: only
    /// for each blocked attacker matching it as the creature blocks; the
    /// blocker is `Objects::TriggeringOther` in it, "with lesser power").
    Blocks {
        what: ObjectFilter,
        each_creature: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        blocked: Option<ObjectFilter>,
    },
    /// "Whenever [filter] becomes blocked" (rule 509.3c: once, when an
    /// unblocked attacker becomes blocked; the attacker is the extra
    /// object) or, with `each_creature`, "whenever [filter] becomes blocked
    /// by a creature" (509.3d: once for each creature blocking it, that
    /// blocker is the extra object, and the attacker the one after it). `by`: "becomes blocked by a [quality]
    /// creature" (509.3d, 509.3f: only blockers matching it as they block;
    /// without `each_creature`, "by one or more [quality] creatures": once,
    /// if any of the blockers declared for it matches).
    BecomesBlocked {
        what: ObjectFilter,
        each_creature: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by: Option<ObjectFilter>,
    },
    /// "Whenever [filter] is tapped for mana" (rule 106.12): with an effect
    /// that adds mana, a triggered mana ability (605.1b), which resolves
    /// at once without the stack (605.4a). The permanent is the extra
    /// object, its controller the extra player.
    TappedForMana(ObjectFilter),
    /// "Whenever [filter] is tapped for [type of] mana" (rule 106.12a: it
    /// triggers when such a mana ability resolves and produces that type of
    /// mana): "whenever you tap a land for {C}". Otherwise as
    /// `TappedForMana` (kept apart so states saved with that variant still
    /// load).
    TappedForManaOfType { what: ObjectFilter, mana: ManaType },
    /// "Whenever [filter] is tapped for mana of the chosen color" (rules
    /// 106.12a, 607.2d: the color chosen as this permanent entered), whoever
    /// taps it; nothing triggers while no color was chosen.
    TappedForManaOfChosenColor(ObjectFilter),
    /// "Whenever [filter]'s ability causes you to add one or more mana of
    /// the chosen color" (rules 605.1b, 607.2d): any ability of it, whoever
    /// controls it and tapped or not, that has this object's controller add
    /// mana; nothing triggers while no color was chosen.
    CausesYouToAddManaOfChosenColor(ObjectFilter),
    /// "Whenever [a creature] attacks a player alone" (rule 506.6: it's
    /// the only creature declared as an attacker attacking that player):
    /// the attacker is the extra object, the player the extra player.
    AttacksPlayerAlone(ObjectFilter),
    /// "Whenever [attacker] attack(s) [defender]" (rule 508.3e: creatures
    /// the first player controls are declared as attackers attacking the
    /// second; with `attacker: Who::Any`, "whenever [defender] is attacked",
    /// 508.3b): once for each player attacked, who is the extra player.
    AttacksPlayer { attacker: Who, defender: Who },
    /// "Whenever [filter] blocks N or more creatures" (rule 509.3e: counted
    /// as blockers are declared): the blocker is the extra object.
    BlocksAtLeast { what: ObjectFilter, n: u32 },
    /// "Whenever this Aura or Equipment becomes unattached from a
    /// permanent" (rule 603.10c: looks back in time, so it triggers even as
    /// the Aura or Equipment leaves the battlefield): that permanent is the
    /// extra object.
    BecomesUnattached,
    /// "Whenever [trigger] during [the active player's] [step]": the trigger
    /// event must happen during that step (of your turn, with `yours`).
    During {
        trigger: Box<Trigger>,
        step: crate::turn::Step,
        yours: bool,
    },
    /// "When [trigger] while [condition]" (rule 603.2): the condition is
    /// part of the trigger event, checked (for the ability's controller and
    /// source) only as the event happens, unlike an intervening "if" (rule
    /// 603.4, `TriggeredAbility::condition`), which is checked again as the
    /// ability resolves.
    While {
        trigger: Box<Trigger>,
        condition: Condition,
    },
    /// "When you cycle this card" (rule 702.29c): when its owner discards
    /// it to pay the cost of its cycling ability. It triggers from whatever
    /// zone the card winds up in.
    CycleThis,
    /// "When this card becomes plotted" (rules 702.170a / 702.170c): it
    /// can't trigger from the battlefield, so it functions in exile, where
    /// the card is as it becomes plotted (113.6k); controlled by the card's
    /// owner.
    BecomesPlotted,
    /// "When you discard this card" (rule 701.9a): it triggers from
    /// whatever zone the card winds up in, like "when you cycle this card"
    /// (702.29c), and not from a hidden zone (603.2f).
    DiscardThis,
    /// "When a spell or ability [an opponent] controls causes you to discard
    /// this card" (rules 701.9a, 603.2): like `DiscardThis`, when the
    /// discard was caused by a spell or ability whose controller `Who`
    /// describes (relative to the discarding player, the card's owner).
    DiscardThisCausedBy(Who),
    /// "Whenever [a player] discards one or more cards" (rules 701.9, 603.2c:
    /// once for the cards a player discards together): it triggers once
    /// for each player whose discards are waiting to go on the stack; the
    /// player is the extra player.
    DiscardsOneOrMore { who: Who },
    /// "Whenever one or more [objects] [event]" (rule 603.2c: an ability
    /// triggers only once each time its trigger event occurs): it triggers on
    /// the first event matching the pattern among events that happen at the
    /// same time (one instruction, cost or check of state-based actions,
    /// `History::group`), and not again for the others. The player the first
    /// event was about is `PlayerRef::Triggering`; for a pattern about
    /// objects, the objects it matched among those events are
    /// `Name::GROUP` to its effect ("them", "one of them") and their
    /// number is `Amount::EventAmount` ("that many"), except that for counters
    /// put on them it's the number of counters across those events ("whenever
    /// one or more loyalty counters are put on planeswalkers you control, put
    /// that many ..."); otherwise the amount is the first event's.
    OneOrMore(EventFilter),
    /// "Whenever [one or more ...] [on] a [permanent or player]" (rule 603.2c:
    /// one event may contain several occurrences): for the events matching the
    /// pattern that happen at the same time (`History::group`), once for each
    /// object or player they're about. "Whenever you put one or more counters
    /// on a permanent or player": counters of several kinds put on one
    /// permanent at once are one occurrence, a proliferate onto three
    /// permanents three. "Whenever one or more creatures you control deal
    /// combat damage to a player": once for each player dealt damage at the
    /// same time, whichever creatures dealt it. That object or player is what
    /// the trigger is about (`Objects::Triggering`, `PlayerRef::Triggering`),
    /// and `Amount::EventAmount` is the total of its
    /// events' amounts ("that much").
    OneOrMoreOnEach(EventFilter),
    /// "Whenever a [kind] counter is put on / removed from [filter]" (rule
    /// 603.2c: one event that puts or removes several counters contains
    /// several occurrences): a counter event matching the pattern triggers
    /// it once for each counter, each with `Amount::EventAmount` 1.
    EachCounter(EventFilter),
    /// "When [condition]" (rule 603.8): a state trigger, which triggers
    /// whenever the game state matches, but not again while it's waiting
    /// to go on the stack or on the stack.
    State(Condition),
    /// "Whenever a [permanent] [is in some state]" ("whenever a creature has
    /// four or more fuse counters on it", rule 603.8): a state trigger for
    /// each permanent matching the filter, which is `Objects::Triggering`.
    /// It doesn't trigger again for one while the ability is waiting to go
    /// on the stack or on the stack for that one.
    StateOfEach(ObjectFilter),
    /// "Whenever [event A] or [event B]" (rule 603.2: the ability triggers
    /// whenever an event matches its trigger event; 603.2c: once per
    /// event): any of these triggers, with what that one carries along.
    AnyOf(Vec<Trigger>),
    /// A chapter ability's trigger (rules 715.2, 107.15a): "{rN}—" means
    /// "when one or more lore counters are put onto this Saga, if the
    /// number of lore counters on it was less than N and became at least
    /// N"; with several numerals ("{rN1}, {rN2}—", 715.2c / 107.15b) it's
    /// one such ability per numeral, so it triggers once for each numeral
    /// crossed. Written with `Ability::chapter` (`mechanics::saga`).
    Chapter(Vec<u32>),
}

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
#[walk(node = activated)]
pub struct ActivatedAbility {
    pub costs: Vec<Cost>,
    pub targets: Vec<TargetSpec>,
    pub effect: Effect,
    /// Rules 605.1 / 605.1a: a mana ability resolves immediately without
    /// using the stack; 605.5: nothing else is a mana ability.
    pub mana_ability: bool,
    /// Rule 602.5d: "Activate only as a sorcery" (also all loyalty
    /// abilities, rule 606.3).
    pub sorcery_speed: bool,
    /// Rule 602.5b: "Activate only once each turn".
    pub once_per_turn: bool,
    /// Rule 113.6: the zone this ability works from (battlefield unless a
    /// card says otherwise, e.g. "Return this card from your graveyard").
    pub from_graveyard: bool,
    /// Rule 113.6b: the ability works while the card is face up in exile
    /// (its text says so: "activate only if this card is exiled"), for the
    /// card's owner; written with [`ActivatedAbility::in_exile`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub from_exile: bool,
    /// Rule 113.6b: the ability works while the card is in the command zone
    /// ("put [this] onto the battlefield from the command zone"), for the
    /// card's owner; written with [`ActivatedAbility::in_command_zone`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub from_command: bool,
    /// Rule 113.6g: the ability works while its source is a spell on the
    /// stack ("activate only if [this spell] is on the stack"); written
    /// with [`ActivatedAbility::on_stack`].
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub from_stack: bool,
    /// "Activate only if ..." / "Activate only during your turn". This and
    /// the restrictions above are activation instructions (rule 602.1b),
    /// not part of the effect; an ability without any may be activated any
    /// time its controller has priority, which is what "activate only as
    /// an instant" says (602.5e).
    pub condition: Option<Condition>,
    /// The ability's oracle text, for display on the stack: written on the
    /// card with `Ability::with_text`, or set by a keyword's builder.
    #[serde(default)]
    pub text: Option<String>,
    /// "Activate only once."
    pub once_ever: bool,
    /// Rule 201.5a: the object whose effect granted this ability, which
    /// the ability's text may name (`ObjectFilter::granting_source`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granted_by: Option<crate::ids::ObjectId>,
    /// "This ability costs {1} less to activate for each [...]" (rules
    /// 602.2b / 601.2f / 118.7a: a reduction of the generic mana in its
    /// cost, determined as it's activated), for the source's controller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub costs_less: Option<Amount>,
    /// "This ability costs {4}{B} less to activate if [...]" (rules 602.2b /
    /// 601.2f / 118.7a-d: the colored mana reduces that color, then generic
    /// mana), determined as it's activated: the counterpart of a spell's
    /// `Ability::CostsLessMana`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub costs_less_mana: Option<ManaReduction>,
    /// "This ability costs {1} more to activate for each [...]" (rules
    /// 602.2b / 601.2f: an increase, added as generic mana before any
    /// reduction), for the source's controller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub costs_more: Option<Amount>,
    /// Rule 702.193a: a power-up ability (`Ability::power_up`), which
    /// effects may refer to.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub power_up: bool,
    /// A cycling or typecycling ability (rules 702.29a, 702.29e), for
    /// "players can't cycle cards" (`WhichAbilities::Cycling`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cycling: bool,
    /// Rule 702.177a: an exhaust ability (`Ability::exhaust`,
    /// `Ability::exhaust_mana`), which effects may refer to ("whenever you
    /// activate an exhaust ability", "exhaust abilities ... cost {2} less").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exhaust: bool,
    /// Rule 702.142a: a boast ability (`Ability::boast`), which effects
    /// may refer to (702.142b: "whenever you activate a boast ability",
    /// "boast abilities you activate cost {1} less").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub boast: bool,
    /// Rule 702.107a: an outlast ability (`Ability::outlast`), which
    /// effects may refer to ("whenever you activate this creature's outlast
    /// ability").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub outlast: bool,
    /// Rule 702.87a: it's a level up ability ("each creature you control
    /// with level up", `KeywordAbility::LevelUp`); `Ability::level_up`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub level_up: bool,
    /// "Spend only [color] mana on X" (rules 107.3, 601.2h): what the X in
    /// its cost is paid with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_color: Option<crate::mana::XMana>,
    /// "Spend only mana of the chosen color to activate this ability"
    /// (rules 602.2b, 601.2h, 607.2d): every mana paid for its cost is of
    /// the color its source chose; while there's none, no mana pays for it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub only_chosen_color: bool,
    /// "X is [amount]" (rule 107.3c: X defined by the text; its controller
    /// doesn't choose it): computed as it's activated, before its costs
    /// are paid, and that's X while it's on the stack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_is: Option<Amount>,
    /// Who may activate it (rules 602.2, 602.1b): its controller unless an
    /// activation instruction says otherwise.
    #[serde(default, skip_serializing_if = "Activator::is_controller")]
    pub activator: Activator,
    /// A modal activated ability's modes ("Choose one —", rule 700.2): the
    /// mode is chosen as it's activated (700.2a,
    /// `GameAction::activate(..).mode(..)`), and its targets and effect
    /// become the ability's. Empty for an ability that isn't modal.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modes: Vec<SpellMode>,
    /// "Choose one that hasn't been chosen —" (rule 700.2): a mode chosen
    /// for this object's ability before (as it was activated, 700.2a) can't
    /// be chosen again; a new object (400.7) starts again. Written with
    /// `Ability::modes_once`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modes_once: bool,
    /// "Choose one that hasn't been chosen this turn —" (rule 700.2): like
    /// `modes_once`, but only this turn's choices count. Written with
    /// `Ability::modes_once_each_turn`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modes_once_each_turn: bool,
    /// "This ability can't be copied" (rule 113.6g: it functions on the
    /// stack): the ability on the stack carries it
    /// (`StackEntry::cant_be_copied`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cant_be_copied: bool,
    /// "Activate only as an instant" (rules 602.5e, 304.5): only while its
    /// player has priority, so a mana ability with it can't be activated
    /// while paying a cost (605.3a). Any other ability already works so.
    /// Written with `Ability::activate_only_as_instant`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub only_as_instant: bool,
    /// "You may spend mana as though it were mana of any color to activate"
    /// it (rule 609.4b).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_color_mana: bool,
    /// "You may spend [blue] mana as though it were mana of any color to
    /// activate" it (rule 609.4b): only mana of this color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub any_color_from: Option<crate::mana::Color>,
}

/// "Costs [mana] less to activate [for each ...]"
/// (`ActivatedAbility::costs_less_mana`, rules 118.7a-d): the symbols `times`
/// times over ("if [condition]": once or not at all, `Amount::IfElse`).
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
pub struct ManaReduction {
    pub mana: ManaCost,
    pub times: Amount,
}

/// A keyword whose activated abilities effects may refer to as a class
/// ("exhaust abilities", "power-up abilities", "ninjutsu abilities"): one
/// that adds rules to the activated ability that follows it, or a keyword
/// that is an activated ability.
#[derive(
    Copy,
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum ActivatedKeyword {
    /// Power-up (rule 702.193a): `ActivatedAbility::power_up`.
    #[default]
    PowerUp,
    /// Exhaust (rule 702.177a): `ActivatedAbility::exhaust`.
    Exhaust,
    /// Ninjutsu (rule 702.49a), and its variant commander ninjutsu
    /// (702.49d): the activated ability `Ability::Ninjutsu` or
    /// `Ability::CommanderNinjutsu` stands for ("ninjutsu abilities you activate cost {1} less",
    /// "whenever you activate a ninjutsu ability").
    Ninjutsu,
    /// Boast (rule 702.142a): `ActivatedAbility::boast`.
    Boast,
    /// Outlast (rule 702.107a): `ActivatedAbility::outlast`.
    Outlast,
    /// Embalm (rule 702.128a): the activated ability `Ability::Embalm`
    /// stands for ("whenever you activate an embalm ability").
    Embalm,
    /// Eternalize (rule 702.129a): the activated ability
    /// `Ability::Eternalize` stands for.
    Eternalize,
}

impl ActivatedKeyword {
    /// Whether `form` is one of this keyword's abilities: an activated
    /// ability, or the activated form of the keyword ability `keyword`
    /// (`None` when it's printed as an activated ability).
    pub fn marks(self, keyword: Option<&Ability>, form: &ActivatedAbility) -> bool {
        match self {
            ActivatedKeyword::PowerUp => form.power_up,
            ActivatedKeyword::Exhaust => form.exhaust,
            ActivatedKeyword::Ninjutsu => matches!(
                keyword,
                Some(Ability::Ninjutsu(_) | Ability::CommanderNinjutsu(_))
            ),
            ActivatedKeyword::Boast => form.boast,
            ActivatedKeyword::Outlast => form.outlast,
            ActivatedKeyword::Embalm => matches!(keyword, Some(Ability::Embalm(_))),
            ActivatedKeyword::Eternalize => matches!(keyword, Some(Ability::Eternalize { .. })),
        }
    }

    /// The keyword `form` is an ability of, if any (see [`Self::marks`]).
    pub fn of(keyword: Option<&Ability>, form: &ActivatedAbility) -> Option<ActivatedKeyword> {
        [
            ActivatedKeyword::PowerUp,
            ActivatedKeyword::Exhaust,
            ActivatedKeyword::Ninjutsu,
            ActivatedKeyword::Boast,
            ActivatedKeyword::Outlast,
            ActivatedKeyword::Embalm,
            ActivatedKeyword::Eternalize,
        ]
        .into_iter()
        .find(|k| k.marks(keyword, form))
    }
}

/// Who may activate an activated ability (rules 602.2, 602.1b).
#[derive(
    Copy,
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum Activator {
    /// Rule 602.2: only its controller.
    #[default]
    Controller,
    /// "Any player may activate this ability" (rule 602.1b): the player who
    /// activates it controls it on the stack and pays its costs (602.2a).
    AnyPlayer,
    /// "Only this creature's owner may activate this ability" (602.1b).
    Owner,
    /// "Only your opponents may activate this ability" (602.1b): an
    /// opponent of its controller, who then controls it on the stack and
    /// pays its costs (602.2a).
    Opponents,
    /// "Only [player] may activate this ability" (602.1b), a player the
    /// text names: "the controller of the enchanted creature"
    /// (`ControllerOfAttached`) or, on a granted ability, "you"
    /// (`ControllerOfGranter`: a resolving spell or ability that grants it
    /// fixes the player then, 611.2c).
    Player(crate::effect::PlayerRef),
}

impl Activator {
    pub fn is_controller(&self) -> bool {
        *self == Activator::Controller
    }
}

/// Rule 113.6: the zone a triggered ability functions from.
#[derive(
    Copy,
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum FunctionsIn {
    /// Rule 113.6: a permanent's ability (the default).
    #[default]
    Battlefield,
    /// Rule 113.6b: while the card is in its owner's graveyard.
    Graveyard,
    /// Rule 113.6b: while the card is face up in exile.
    Exile,
    /// Rule 113.6b: while the card is in the command zone ("if this card is
    /// in the command zone").
    Command,
    /// Rule 113.6b: in the command zone and on the battlefield both ("if
    /// [this] is in the command zone or on the battlefield", the ability
    /// word eminence, 207.2c).
    CommandOrBattlefield,
}

impl FunctionsIn {
    pub fn is_battlefield(&self) -> bool {
        *self == FunctionsIn::Battlefield
    }

    /// Rule 113.6b: whether the ability functions in `zone` (one zone).
    pub fn covers(self, zone: FunctionsIn) -> bool {
        self == zone
            || (self == FunctionsIn::CommandOrBattlefield
                && matches!(zone, FunctionsIn::Command | FunctionsIn::Battlefield))
    }
}

/// `TriggeredAbility::functions_in`, or a save's `from_graveyard` flag
/// (`true`: the graveyard).
fn functions_in_or_saved_flag<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<FunctionsIn, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Flag(bool),
        Zone(FunctionsIn),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Flag(true) => FunctionsIn::Graveyard,
        Saved::Flag(false) => FunctionsIn::Battlefield,
        Saved::Zone(z) => z,
    })
}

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
#[walk(node = triggered)]
pub struct TriggeredAbility {
    pub trigger: Trigger,
    /// Rule 603.4: an "intervening if" clause, checked both when the ability
    /// would trigger and when it resolves.
    pub condition: Option<Condition>,
    /// What it may target, including limits its text states after the
    /// effect (rule 603.1a).
    pub targets: Vec<TargetSpec>,
    pub effect: Effect,
    /// Rule 700.2 / 603.3c: a modal trigger's modes; the mode is chosen as
    /// the ability is put on the stack. Empty for non-modal triggers.
    pub modes: Vec<SpellMode>,
    /// "This ability triggers only once each turn" (rule 603.2h).
    pub once_per_turn: bool,
    /// "This ability triggers only twice each turn": how many times, when
    /// it's more than once (rule 603.2h). Written with
    /// `Ability::triggers_only_times_each_turn`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub times_per_turn: Option<u32>,
    /// "This ability triggers only once": once for the object's lifetime
    /// (rule 603.2; a new object, 400.7, may trigger it again). Written with
    /// `Ability::triggers_only_once`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub once_ever: bool,
    /// Rules 113.6 / 113.6b: the zone the ability functions from: the
    /// battlefield, or, when its text says so, a graveyard or exile ("if
    /// this card is exiled with an egg counter on it"). Saved before exile
    /// was possible as the flag `from_graveyard`, which still loads.
    #[serde(
        default,
        alias = "from_graveyard",
        deserialize_with = "functions_in_or_saved_flag",
        skip_serializing_if = "FunctionsIn::is_battlefield"
    )]
    pub functions_in: FunctionsIn,
    /// "Choose one that hasn't been chosen" (rule 700.2c).
    pub modes_once: bool,
    /// Rule 700.2d: how many modes are chosen ("Choose two —"); 0 or 1
    /// means one.
    #[serde(default)]
    pub choose: u32,
    /// The ability's oracle text, for display on the stack: written on the
    /// card with `Ability::with_text`, or set by a keyword's builder.
    #[serde(default)]
    pub text: Option<String>,
    /// "[You may do X.] Do this only once each turn" (rule 603.2h): it
    /// triggers only if its controller hasn't done X this turn; the effect
    /// records doing it with `Effect::DoneOnceThisTurn`.
    #[serde(default)]
    pub do_only_once_each_turn: bool,
    /// "Choose up to [one / N] —" (rule 700.2b): its controller may choose
    /// no mode (or stop before N), and with none the ability is removed from
    /// the stack.
    #[serde(default)]
    pub choose_up_to: bool,
    /// "Choose one that hasn't been chosen this turn" (rule 700.2): like
    /// `modes_once`, but only this turn's choices count.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modes_once_each_turn: bool,
    /// "Choose one at random —" (rules 700.2, 700.2b): the mode is chosen
    /// as the ability is put on the stack, at random among the modes that
    /// can be chosen, by no player (`state.rng`). Written with
    /// `Ability::modes_at_random`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modes_at_random: bool,
    /// Rule 700.2d: "choose [up to] X —", X computed as the ability is put
    /// on the stack (603.3c, 608.2h); it replaces `choose`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choose_amount: Option<Amount>,
    /// Rule 700.2d: "choose one or both" / "one or more —": at least this
    /// many modes (with `choose_up_to`, up to `choose`). Equal to `choose`
    /// with `choose_up_to`: "you may choose N", none or all N
    /// (`Ability::choosing_all_or_none`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choose_min: Option<u32>,
    /// Rules 603.3d / 601.2c: "[player] chooses target ...": the first
    /// player this denotes as the ability triggers chooses its targets. The
    /// target descriptions still mean the ability's controller by "you" and
    /// "an opponent" (rule 109.5: "target creature card of an opponent's
    /// choice from your graveyard"), so what the text says about the choosing
    /// player names them as the trigger event does ("target creature that
    /// player controls": `ControllerFilter::TriggeringPlayer`). `None`: its
    /// controller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub targets_chosen_by: Option<crate::effect::PlayerRef>,
    /// Rule 702.21a: this is a ward ability (set by `Ability::ward` and
    /// `Ability::ward_with`), for "ward abilities of those creatures don't
    /// trigger" (`StaticAbility::WardDoesntTrigger`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ward: bool,
    /// Rule 702.165a: this is a backup ability (set by
    /// `CardDefinition::with_backup`), for "becomes the target of a backup
    /// ability" (`EventPredicate::BackupAbility`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub backup: bool,
    /// Rule 702.45a: this is a bushido ability (set by `Ability::bushido`
    /// and `Ability::bushido_x`), for "each point of bushido it has"
    /// (`Quantity::TotalBushido`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bushido: bool,
    /// Rules 603.3d / 107.3: "where X is [amount]", X computed as the
    /// ability triggers, for its targets' restrictions and its effect
    /// (`Amount::X`). An ability that looks back in time (603.10a) counts
    /// the permanents on the battlefield as it was right before the event,
    /// the ones that left it then included. Written with
    /// `Ability::with_x_is`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x_is: Option<Amount>,
    /// Rule 201.5a: the object whose effect granted this ability, which
    /// the ability's text may name ("you may sacrifice [the Equipment]":
    /// `ObjectFilter::granting_source`); set as it's granted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granted_by: Option<crate::ids::ObjectId>,
}

impl ActivatedAbility {
    /// Rule 606.1: a loyalty ability, one with a loyalty symbol in its cost
    /// ("[−X]" too, 107.7).
    pub fn is_loyalty(&self) -> bool {
        self.costs
            .iter()
            .any(|c| matches!(c, Cost::Loyalty(_) | Cost::LoyaltyMinusX))
    }

    /// Rules 113.6j / 113.6m: an ability whose cost ("discard this card",
    /// "exile this card from your hand") or effect ("put this card from
    /// your hand onto the battlefield") moves the card out of its owner's
    /// hand functions only there; so does one whose cost is "reveal this
    /// card from your hand" (113.6j: it can't be paid on the battlefield;
    /// 701.20a).
    pub fn functions_only_from_hand(&self) -> bool {
        fn moves_this_card_from_hand(effect: &Effect) -> bool {
            match effect {
                Effect::Sequence(effects) => effects.iter().any(moves_this_card_from_hand),
                Effect::PutOntoBattlefield {
                    what: crate::effect::Objects::Matching(filter),
                    ..
                } => *filter == ObjectFilter::this_card_in_hand(),
                _ => false,
            }
        }
        self.costs.contains(&Cost::DiscardThis)
            || self.costs.contains(&Cost::ExileThisFromHand)
            || self.costs.contains(&Cost::RevealThis)
            || moves_this_card_from_hand(&self.effect)
    }

    /// "[Costs]: [effect]" with no restrictions; builders adjust the rest.
    pub fn new(costs: Vec<Cost>, targets: Vec<TargetSpec>, effect: Effect) -> Self {
        ActivatedAbility {
            granted_by: None,
            costs,
            // Rule 601.2c: a target after "up to N target ...".
            targets: TargetSpec::places(targets),
            effect,
            mana_ability: false,
            sorcery_speed: false,
            once_per_turn: false,
            from_graveyard: false,
            from_exile: false,
            from_command: false,
            from_stack: false,
            condition: None,
            text: None,
            once_ever: false,
            costs_less: None,
            costs_less_mana: None,
            costs_more: None,
            power_up: false,
            cycling: false,
            exhaust: false,
            boast: false,
            outlast: false,
            level_up: false,
            x_color: None,
            only_chosen_color: false,
            x_is: None,
            activator: Activator::Controller,
            modes: vec![],
            modes_once: false,
            modes_once_each_turn: false,
            cant_be_copied: false,
            only_as_instant: false,
            any_color_mana: false,
            any_color_from: None,
        }
    }

    /// "This ability costs [mana] less to activate if [condition]" (rules
    /// 601.2f, 118.7a-d): `costs_less_mana`.
    pub fn costing_mana_less_if(self, mana: &str, condition: Condition) -> Self {
        ActivatedAbility {
            costs_less_mana: Some(ManaReduction {
                mana: ManaCost::parse(mana).expect("bad cost reduction"),
                times: Amount::IfElse {
                    condition: Box::new(condition),
                    then: Box::new(Amount::Fixed(1)),
                    otherwise: Box::new(Amount::Fixed(0)),
                },
            }),
            ..self
        }
    }

    /// Rule 113.6b: "activate only if this card is exiled": the ability
    /// works only while the card is face up in exile.
    pub fn in_exile(self) -> Self {
        ActivatedAbility {
            from_exile: true,
            ..self
        }
    }

    /// Rule 113.6b: the ability works only while the card is in the command
    /// zone.
    pub fn in_command_zone(self) -> Self {
        ActivatedAbility {
            from_command: true,
            ..self
        }
    }

    /// Rule 113.6g: "activate only if this spell is on the stack".
    pub fn on_stack(self) -> Self {
        ActivatedAbility {
            from_stack: true,
            ..self
        }
    }
}

impl TriggeredAbility {
    /// Rule 603.2h: how many times it may trigger each turn, if its text
    /// limits it.
    pub(crate) fn limit_each_turn(&self) -> Option<u32> {
        self.times_per_turn
            .or_else(|| self.once_per_turn.then_some(1))
    }

    /// A non-modal triggered ability with no restrictions; builders adjust
    /// the rest.
    fn new(trigger: Trigger, targets: Vec<TargetSpec>, effect: Effect) -> Self {
        TriggeredAbility {
            trigger,
            condition: None,
            // Rule 601.2c: a target after "up to N target ...".
            targets: TargetSpec::places(targets),
            effect,
            modes: vec![],
            once_per_turn: false,
            times_per_turn: None,
            once_ever: false,
            functions_in: FunctionsIn::Battlefield,
            modes_once: false,
            choose: 0,
            text: None,
            do_only_once_each_turn: false,
            choose_up_to: false,
            modes_once_each_turn: false,
            modes_at_random: false,
            choose_amount: None,
            choose_min: None,
            targets_chosen_by: None,
            ward: false,
            backup: false,
            bushido: false,
            x_is: None,
            granted_by: None,
        }
    }
}

/// Static abilities (rule 604) the engine understands. Filters are
/// evaluated for the source's controller with the source as "this";
/// `ObjectFilter::attached_self()` means the source itself.
#[allow(clippy::large_enum_variant)]
/// `StaticAbility::IfCommander`: what's said of a commander.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum CommanderText {
    /// "Equipped creature has protection from each color that's not in your
    /// commander's color identity". Rule 903.4f: that part of the ability
    /// does nothing without a commander (no protection ability at all).
    ProtectionFromOtherColors,
    /// "Rather than pay {2} for each previous time you've cast this spell
    /// from the command zone this game, pay 2 life that many times": of the
    /// additional cost rule 903.8 gives a commander's spell, which no other
    /// spell has.
    TaxPaidWithLife,
    /// "If [this] is your commander, choose a color before the game begins.
    /// [This] is the chosen color" (rule 903.4b): the color it has printed,
    /// when it isn't a commander.
    ChosenColor,
}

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
#[walk(node = static_ability)]
pub enum StaticAbility {
    /// "[Filter permanents] enter tapped" (a replacement effect, 614.1c).
    EntersTapped { filter: ObjectFilter },
    /// "[Filter permanents] enter untapped" (a replacement effect, 614.1c),
    /// whatever the instruction putting them there says; with "enters
    /// tapped" effects, the order of rule 616.1 decides.
    EntersUntapped { filter: ObjectFilter },
    /// "[This creature] enters prepared" (rules 723.3a, 614.1c: a
    /// replacement effect modifying how it enters; the copy of its prepare
    /// spell is created as it gains the designation, 723.3c).
    EntersPrepared { filter: ObjectFilter },
    /// "[Filter creatures] enter tapped and attacking" (rules 614.1c,
    /// 508.4): a replacement effect modifying how they enter; what each
    /// attacks is its controller's choice as it enters (an "as this
    /// enters" choice, `EnterChoiceKind::AttackTarget`, when there's more
    /// than one), unless another effect putting it onto the battlefield
    /// attacking specifies it (508.4e). It's attacking only under the rules
    /// of 506.3 (a creature, its controller the attacking player).
    EntersTappedAndAttacking { filter: ObjectFilter },
    /// "As this enters, you may behold a [quality]. If you don't, it enters
    /// tapped" (rules 614.12, 701.4a): answered as an "as this enters"
    /// choice (`EnterChoiceKind::BeholdOrEnterTapped`). A filter naming the
    /// hand is "you may reveal a [quality] card from your hand" (701.20a;
    /// `StaticAbility::reveal_from_hand_or_enters_tapped`).
    BeholdOrEntersTapped { filter: ObjectFilter },
    /// "You may have this enter tapped. If you do, [effect]" (rules 614.1c,
    /// 614.12a): answered as an "as this enters" choice
    /// (`EnterChoiceKind::MayEnterTapped`). `then` is followed as it enters
    /// for its controller with it as "this", as `AsEntersEffect` is.
    MayEnterTapped { then: Box<Effect> },
    /// "[Filter permanents] enter with N [kind] counters [if condition]"
    /// (rules 614.1c, 122.6a: put there by its controller), N computed for
    /// the source's controller. Granted by a resolving effect ("that
    /// creature enters with ... for each ..."), N is fixed as the effect
    /// is created (608.2h).
    EntersWithCounters {
        filter: ObjectFilter,
        counter: CounterKind,
        count: Amount,
        condition: Option<Condition>,
    },
    /// "[Filter permanents] enter with [two +1/+1 counters and a lifelink
    /// counter] [if condition]" (rules 614.1c, 122.6a): one replacement
    /// effect for counters of several kinds, so that an effect that changes
    /// how many counters are put on it sees them all (614.5, 614.16).
    EntersWithCountersOfKinds {
        filter: ObjectFilter,
        counters: Vec<(CounterKind, u32)>,
        condition: Option<Condition>,
    },
    /// "For each kind of counter on [this], [filter permanents] enter with a
    /// counter of that kind on them" (rules 614.1c, 122.6a).
    EntersWithEachKindOfCounter { filter: ObjectFilter },
    /// "[Filter permanents] enter as [a Mutant in addition to their other
    /// types]" (rules 614.1c, 611.2e): a replacement effect modifying how
    /// they enter; the changes apply from the moment each enters (so its
    /// "enters" triggers and 614.12 see them) for as long as it stays on
    /// the battlefield.
    EntersAs {
        filter: ObjectFilter,
        changes: crate::effect::CharacteristicChanges,
    },
    /// "[Filter] get +X/+Y" (layer 7c, rule 613.4c), X and Y computed for
    /// the source's controller with the source as "this".
    ModifyPowerToughness {
        filter: ObjectFilter,
        power: Amount,
        toughness: Amount,
    },
    /// "[Filter] have [ability]" (layer 6, 613.1f): keywords are
    /// `Ability::Keyword`.
    GrantAbility {
        filter: ObjectFilter,
        ability: Box<Ability>,
    },
    /// Characteristic-defining power/toughness (604.3, 613.4a): "*/*",
    /// printed on the card it defines (604.3a).
    CharacteristicPowerToughness { power: Amount, toughness: Amount },
    /// Characteristic-defining subtypes (604.3, 613.3): "[this] is also a
    /// Cleric, Rogue, Warrior, and Wizard", printed on the card it defines,
    /// adding these subtypes in every zone before other layer-4 effects.
    CharacteristicSubtypes(Vec<String>),
    /// "[Filter] is/are a ..." (rule 613): type, color, ability and base
    /// power/toughness changes to whatever matches ("enchanted permanent",
    /// "this creature", "nonbasic lands", "all Swamps").
    SetCharacteristics {
        filter: ObjectFilter,
        changes: crate::effect::CharacteristicChanges,
    },
    /// "As long as [condition], [ability]" (rule 611.3a: static effects
    /// apply only while their condition holds).
    Conditional {
        condition: Condition,
        ability: Box<StaticAbility>,
    },
    /// A combat or untap restriction on [filter] (rules 508.1d, 509.1b,
    /// 502.2): "can't attack", "can't be blocked by ...", "attacks each
    /// combat if able", "doesn't untap".
    Restriction {
        filter: ObjectFilter,
        restriction: Restriction,
    },
    /// A replacement effect (rule 614.1a): "if [event] would happen,
    /// [instead]".
    Replace {
        event: ProposedEvent,
        instead: Instead,
    },
    /// A prevention effect (rule 615.1): "prevent all [combat] damage that
    /// would be dealt [to filter permanents] [to players] [by filter
    /// sources]"; with neither `to` nor `to_player`, damage to anything.
    /// Rule 609.7c: `from` matches a source wherever it is, permanent or
    /// not; `ObjectFilter::affected` in it is the permanent that would be
    /// dealt the damage ("dealt to a creature by another creature if they
    /// share a color").
    Prevent {
        combat: Option<bool>,
        to: Option<ObjectFilter>,
        /// "... to you" / "... to a player": damage to a player `Who`
        /// describes (relative to this ability's controller).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to_player: Option<Who>,
        from: Option<ObjectFilter>,
        /// How much of each damage event it prevents (rule 615.10).
        #[serde(default, skip_serializing_if = "PreventionAmount::is_all")]
        amount: PreventionAmount,
        /// "... and [effect]" (rule 615.5: an additional effect, right after
        /// the prevention), followed for this ability's controller with its
        /// source as "this"; `Amount::EventAmount` is the damage prevented
        /// ("put that many +1/+1 counters on him"). Rule 615.12: it happens
        /// even when the damage can't be prevented, with the damage the effect
        /// applied to. Rule 510.2: without `from` ("if damage would be dealt
        /// to [it]") the effect applies once to all the damage dealt to it at
        /// the same time, and follows this once, after that damage; with
        /// `from` ("if a source [you control] would deal damage",
        /// `ObjectFilter::in_zone(FilterZone::Any)` for any source) it applies
        /// to each source's damage, and `then` names that source
        /// `Objects::Triggering` ("the source's controller draws cards equal
        /// to the damage prevented this way":
        /// `ControllerOf(That::Triggering)`, `Amount::PreventedThisWay`), and
        /// what it would have been dealt to `Objects::TriggeringOther`.
        /// Without `from`, what the damage would have been dealt to is
        /// `Objects::Triggering` ("put a +1/+1 counter on that creature for
        /// each 1 damage prevented this way").
        #[serde(default, skip_serializing_if = "Option::is_none")]
        then: Option<Box<Effect>>,
    },
    /// "[Filter creatures] can't attack [you] unless their controller pays
    /// [cost] for each [of them] that's attacking [you]" (rules 508.1d,
    /// 508.1h): a cost to attack, per matching attacker attacking a player
    /// `defending` describes (relative to this ability's controller).
    /// Written with `StaticAbility::cost_to_attack(..)` and its modifiers.
    CostToAttack {
        attackers: ObjectFilter,
        defending: Who,
        cost: ManaCost,
        /// "... attack you or planeswalkers you control". With `defending`
        /// anyone ("can't attack unless ..."), whatever is attacked, a
        /// battle too.
        #[serde(default)]
        planeswalkers: bool,
        /// "... can't attack planeswalkers you control unless ...": only an
        /// attack on a planeswalker costs this, not one on the player.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        only_planeswalkers: bool,
        /// Costs other than mana (rule 508.1h: "can't attack unless you
        /// sacrifice two Islands"), paid with the declaration's payment
        /// (`AdditionalCost::Sacrifice`, ...), judged with the attacker as
        /// "this".
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        other: Vec<Cost>,
        /// "Pays {X} for each of those creatures, where X is [amount]"
        /// (rules 508.1d, 508.1h, 107.3c: the text defines X): each X in
        /// `cost` is this amount, computed for this ability's controller as
        /// the attackers are declared. `None`: the cost has no X.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_is: Option<Amount>,
    },
    /// "No more than N creatures can attack [you] each combat" (rule
    /// 508.1c: a restriction on the declaration of attackers as a whole):
    /// at most N of the declared attackers attack a player `defending`
    /// describes, relative to this ability's controller (planeswalkers and
    /// battles aren't counted), or at most N attack at all with `None`.
    MaxAttackersEachCombat {
        n: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        defending: Option<Who>,
    },
    /// "No more than N creatures can block each combat" (rule 509.1b: a
    /// restriction on the declaration of blockers as a whole), however many
    /// attackers each of them blocks.
    MaxBlockersEachCombat { n: u32 },
    /// "[Players] must attack [defenders] or a planeswalker they control
    /// with at least one creature each combat if able" (rule 508.1d): one
    /// requirement on the declaration of attackers as a whole, obeyed when
    /// at least one creature attacks such a player (or, with
    /// `planeswalkers`, a planeswalker such a player controls; with
    /// `battles`, a battle such a player protects, 508.1b). `players` and
    /// `defenders` are relative to this ability's controller. "[Players]
    /// must attack with at least one creature each combat if able" is
    /// obeyed by attacking anything. Written with
    /// `StaticAbility::must_attack_with_at_least_one(..)` and
    /// `StaticAbility::must_attack_with_at_least_one_creature(..)`.
    AttackWithAtLeastOneIfAble {
        players: Who,
        defenders: Who,
        #[serde(default)]
        planeswalkers: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        battles: bool,
    },
    /// "[Filter creatures] can't block [filter creatures] unless their
    /// controller pays [cost] for each of those creatures" (rules
    /// 509.1c-d): a cost to block, for each matching blocker, or with
    /// `attackers`, for each matching attacker a matching blocker blocks
    /// ("can't block creatures with power 3 or greater unless you pay
    /// {1}"). Written with `StaticAbility::cost_to_block(..)` and its
    /// modifiers.
    CostToBlock {
        blockers: ObjectFilter,
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attackers: Option<ObjectFilter>,
        /// Costs other than mana, as in `CostToAttack` (rule 509.1d).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        other: Vec<Cost>,
        /// What each X in `cost` is, as in `CostToAttack` (107.3c).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_is: Option<Amount>,
    },
    /// "[Players / your opponents] can't cast [filter] spells" (rule 101.2:
    /// the prohibition wins). Rule 601.3a: the spell is judged with the
    /// choices made while proposing it (the value of X counts toward its
    /// mana value on the stack, 202.3e).
    CantCast { spells: ObjectFilter, casters: Who },
    /// "[You / players] can't play lands" (rules 305.1, 101.2: the
    /// prohibition wins over any permission to play one).
    ///
    /// With `from`, only lands played from that zone ("your opponents
    /// can't play land cards from graveyards"). With `lands`, only lands
    /// that match it ("lands with the chosen name can't be played", 201.4).
    /// Written with `StaticAbility::cant_play_lands` /
    /// `cant_play_lands_from` / `cant_play_lands_matching`.
    CantPlayLands {
        players: Who,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<crate::target::FilterZone>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lands: Option<ObjectFilter>,
    },
    /// "[You] can cast spells only any time [you] could cast a sorcery"
    /// (rules 307.1, 101.2: the restriction wins over flash): a player's
    /// ability, given to opponents with `ForPlayers` ("each opponent can
    /// cast spells only any time they could cast a sorcery"). Casting a
    /// spell while another resolves (608.2g) isn't affected.
    CastOnlyAsSorcery,
    /// "[Spells and abilities your opponents control / triggered abilities
    /// you control] can't cause you to [discard cards / sacrifice or exile
    /// permanents]" (rule 101.2): an effect of one makes this ability's
    /// controller do none of it, and gives them no option to. Paying the
    /// cost of a spell or ability isn't caused by an effect. (Its older
    /// name, in saved states, is for opponents' spells and abilities.)
    #[serde(alias = "OpponentsCantCauseYouTo")]
    CantCauseYouTo {
        #[serde(default)]
        causes: Causes,
        discard: bool,
        sacrifice: bool,
        /// Exile a permanent they control.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        exile: bool,
        /// Only these permanents ("creature tokens you control"), judged
        /// for this ability's controller; `None`: any.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        objects: Option<ObjectFilter>,
    },
    /// "For each {B} in a cost, you may pay 2 life rather than pay that
    /// mana": of every cost its controller pays, a spell's, an ability's, a
    /// special action's or one paid as something resolves (rules 118.1,
    /// 601.2h, 602.2b, 118.12, 118.13; `Payment::phyrexian_life`,
    /// `GameState::life_for_mana`). It changes how a cost is paid, not the
    /// cost.
    PayLifeForMana(crate::mana::Color),
    /// A player's ability: they ignore the effect of `source`'s static
    /// abilities that offered it (rule 116.2d: "any player may pay [cost]
    /// for that player to ignore this effect until end of turn"); given by
    /// taking that special action, until end of turn. `source` is that
    /// permanent as it was then (a new object after a zone change, 400.7,
    /// isn't ignored).
    IgnoresEffectOf { source: crate::ids::ObjectId },
    /// A player's ability "you can't play cards from your hand" (rule
    /// 101.2: the prohibition wins): no spell is cast from their hand
    /// (601.2a, 601.3) and no land played from it (305.1); cards elsewhere
    /// stay playable. Given by `Effect::player_gets` ("until your
    /// next turn, ... they can't play cards from their hand").
    CantPlayFromHand,
    /// "Planeswalkers' loyalty abilities you activate cost an additional
    /// [+N / −N] to activate" (rule 606.5: combined with the ability's own
    /// loyalty cost into one).
    AdditionalLoyaltyCost(i32),
    /// "You may spend [color] mana as though it were mana of any color to
    /// pay the activation costs of [filter]'s abilities" (rule 609.4b);
    /// `mana` `None`: any mana, colorless included ("you may spend mana as
    /// though it were mana of any color to activate those abilities"). (A
    /// state saved when `mana` was always a color reads as that color.)
    SpendAsThoughAnyColor {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mana: Option<crate::mana::Color>,
        abilities_of: ObjectFilter,
        /// "Mana of any type": as though it were colorless too.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        any_type: bool,
    },
    /// "You may spend mana [other than `except` mana] only as though it were
    /// colorless mana" (rule 609.4b), for every cost its controller pays: it
    /// pays a generic or colorless cost, never a colored one, whatever else
    /// lets them spend it (101.2).
    SpendManaOnlyAsColorless {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        except: Option<crate::mana::Color>,
    },
    /// "You may spend [mana / white mana] as though it were mana of any
    /// color / red mana" (rule 609.4b), for every cost its controller pays,
    /// or only "to cast [`spells`] spells": `mana` is the mana spent
    /// (`None`: any mana, colorless included), `as_color` what it counts as
    /// (`None`: any color). It changes only how the cost may be paid, not
    /// the cost or what mana was spent. Builder
    /// `StaticAbility::spend_mana_as_though`, `.for_spells(..)`.
    SpendManaAsThough {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mana: Option<crate::mana::Color>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        as_color: Option<crate::mana::Color>,
        /// Only to cast spells matching this (judged as the spell is cast,
        /// 601.2f-h); `None`: every cost.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spells: Option<ObjectFilter>,
        /// "Mana from snow sources" (rules 609.4b, 106.3): only mana a snow
        /// source produced is spent this way.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        snow_only: bool,
    },
    /// "Spells [casters] cast that target this [permanent] cost an
    /// additional N life to cast" (rules 601.2f, 118.8: an additional cost
    /// added to the total cost; 119.4: it can be paid only with that much
    /// life), `casters` relative to this ability's controller; once for
    /// each such ability of each permanent the spell targets.
    TargetingThisCostsLife { casters: Who, life: u32 },
    /// "Spells [casters] cast that target this [permanent] cost {N} more to
    /// cast" (rule 601.2f: a cost increase, determined after the targets
    /// are chosen in 601.2c), `casters` relative to this ability's
    /// controller; once for each such ability of each permanent the spell
    /// targets.
    TargetingThisCostsMore { casters: Who, amount: u32 },
    /// "Spells [casters] cast that target [target] cost {N} less to cast"
    /// (rules 601.2f, 118.7a: a reduction of generic mana, determined
    /// after the targets are chosen in 601.2c), `casters` relative to this
    /// ability's controller and `target` judged with this ability's source
    /// as "this" ("this creature": `ObjectFilter::attached_self()`;
    /// "enchanted player": `ControllerFilter::EnchantedPlayer`); once for
    /// each such ability, however many of the spell's targets match.
    TargetingCostsLess {
        casters: Who,
        target: crate::target::TargetFilter,
        amount: u32,
    },
    /// "[Filter] spells you cast have [ability]" (rule 610.5: each spell
    /// gains it as it's cast, so e.g. affinity reduces its cost).
    SpellsYouCastHave {
        spells: ObjectFilter,
        ability: Box<Ability>,
    },
    /// "This spell can't be copied" (rule 113.6g: it functions on the
    /// stack): an effect that would copy it creates no copy.
    CantBeCopied,
    /// "As you cascade, [effect]" (rule 702.85b): an action its controller
    /// may take with the cards their cascade ability exiled, after the
    /// exiling and before choosing whether to cast the last one (or, with
    /// none to cast, before the rest go to the bottom). The effect is part
    /// of the cascade ability's resolution: `Name::EXILED` is the
    /// exiled cards, "you" the cascading player.
    AsYouCascade(Box<crate::effect::Effect>),
    /// "You may play an additional land on each of your turns" (rule 305.2a).
    AdditionalLand,
    /// "[Each player / each opponent] may play an additional land on each
    /// of their turns" (rules 305.2, 305.2a), `who` relative to this
    /// ability's controller.
    PlayersPlayAdditionalLand { who: Who },
    /// "You may play any number of lands on each of your turns" (rule
    /// 305.2: no limit on the number).
    AnyNumberOfLands,
    /// "Plotting [cards] costs {amount} less" (rules 702.170e, 118.7a): the
    /// generic mana of the plot special action's cost, when this ability's
    /// controller plots a card matching `cards` (judged where it is before
    /// it's exiled: "cards from your hand" is a hand filter).
    PlotCostReduction { cards: ObjectFilter, amount: u32 },
    /// "You may plot [cards]" (rule 702.170f): the plot abilities of the
    /// cards matching `cards` function where they are (the top of your
    /// library), and plotting one exiles it from there.
    MayPlot { cards: ObjectFilter },
    /// "[Spells matching the filter] you cast cost {amount} less" (rule 118.7a),
    /// optionally once per object matching `per`, counted as the total cost
    /// is determined (601.2f) for this ability's controller with its source
    /// as "this" ("for each card exiled with [this]").
    CostReduction {
        spells: ObjectFilter,
        amount: u32,
        per: Option<ObjectFilter>,
    },
    /// "[Spells matching the filter] you cast cost {X} less to cast, where X
    /// is [amount]" (rule 118.7a: a reduction of the generic mana), X
    /// computed as the total cost is determined (601.2f) for this ability's
    /// controller with its source as "this".
    CostReductionBy {
        spells: ObjectFilter,
        amount: Amount,
    },
    /// "[Spells matching the filter] you cast cost [mana symbols] less to
    /// cast" (rules 118.7b-d: each colored or colorless symbol reduces that
    /// mana, or generic mana when the cost has none of it left), once per
    /// object matching `per` if given ("for each land you control with a
    /// flood counter on it"; none, no reduction).
    CostReductionMana {
        spells: ObjectFilter,
        mana: ManaCost,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        per: Option<ObjectFilter>,
        /// "This effect reduces only the amount of colored mana you pay":
        /// a colored symbol the cost has no mana of that color left for
        /// reduces nothing (the exception the card states to 118.7c's
        /// generic fallback). Built with `.reducing_only_colored_mana()`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        colored_only: bool,
    },
    /// "Activated abilities of [filter sources] cost {N} less to activate"
    /// (rules 602.2b / 601.2f / 118.7a: a reduction of the generic mana in
    /// the activation cost, never below {0}), N computed for this
    /// ability's controller with its source as "this". Mana abilities
    /// included. With `targeting`, only abilities activated with a target
    /// matching it ("... that target this creature"), judged once the
    /// targets are chosen (601.2c before 601.2f), the same way. With
    /// `min_mana`, "this effect can't reduce the mana in that cost to less
    /// than [one] mana": it stops where the cost's mana (its mana value, X
    /// as chosen) would drop below that (601.2f: such reductions are
    /// applied before the others, the order best for the player). Written
    /// with `StaticAbility::activation_cost_reduction` /
    /// `activation_cost_reduction_targeting`, then `.leaving_at_least(n)`,
    /// narrowed by kind (`abilities`, `.unless_mana_abilities()`) and by
    /// who activates them (`activators`, `.activated_by(..)`).
    ActivationCostReduction {
        sources: ObjectFilter,
        amount: Amount,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        targeting: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        min_mana: u32,
        /// Which of those abilities it reduces, by kind (605.1a, 606.3):
        /// "abilities ... that aren't mana abilities".
        #[serde(default, skip_serializing_if = "WhichAbilities::is_included")]
        abilities: WhichAbilities,
        /// Whose activations it reduces ("abilities you activate", 602.2:
        /// relative to this ability's controller); `None` for anyone's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        activators: Option<Who>,
    },
    /// "Your maximum hand size is N" (rule 402.2: an effect may set it),
    /// N computed for this ability's controller with its source as "this"
    /// whenever the hand size is asked ("seven minus the number of those
    /// card types"; 613.10: effects on players); never below 0. A saved
    /// number reads as `Amount::Fixed`.
    MaximumHandSize(#[serde(deserialize_with = "crate::effect::amount_or_number")] Amount),
    /// "Your maximum hand size is increased by N" / "reduced by N"
    /// (negative; rule 402.2): a change to whatever maximum hand size the
    /// player has, applied with the other hand-size effects in timestamp
    /// order (613.11), N computed for this ability's controller with its
    /// source as "this". A player with no maximum hand size keeps none;
    /// the size never goes below 0. Give it to opponents with
    /// `ForPlayers`.
    MaximumHandSizeChange(Amount),
    /// A static ability that affects players ("you ...": "your maximum hand
    /// size is N", "you play with your hand revealed") given to `players`
    /// rather than the controller ("your opponents play with their hands
    /// revealed", "the chosen player's maximum hand size is four"; rule
    /// 613.10: effects on players), `players` judged relative to this
    /// object's controller and with it as the source.
    ForPlayers {
        players: crate::target::ControllerFilter,
        ability: Box<StaticAbility>,
    },
    /// "[Spells matching the filter] cost {amount} more to cast" (rules
    /// 601.2f, 118.7): a cost increase, for any caster. The filter is
    /// matched against the spell being cast with this ability's controller
    /// as "you" ("spells your opponents cast").
    CostIncrease { spells: ObjectFilter, amount: u32 },
    /// "[Spells matching the filter] cost {X} more to cast, where X is
    /// [amount]" (rules 601.2f, 118.7): a generic cost increase, for any
    /// caster, X computed as the total cost is determined for this
    /// ability's controller with its source as "this" and the spell's
    /// chosen targets as the targets ("spells your opponents cast cost {1}
    /// more to cast for each target": `Amount::TargetsChosen`). The
    /// counterpart of `CostReductionBy`.
    CostIncreaseBy {
        spells: ObjectFilter,
        amount: Amount,
    },
    /// "[Spells matching the filter] cost [mana symbols] more to cast"
    /// ("black spells you cast cost {B} more to cast", rule 601.2f: a cost
    /// increase added to the total cost, colored symbols included), for
    /// any caster; the filter is matched as for `CostIncrease`.
    CostIncreaseMana {
        spells: ObjectFilter,
        mana: ManaCost,
    },
    /// "Activated abilities of [filter sources] cost [mana] more to
    /// activate" (rules 602.2b / 601.2f: a cost increase added to the
    /// activation cost before reductions apply); the filter is judged for
    /// this ability's controller with its source as "this" ("enchanted
    /// creature"). `abilities` says which of them it applies to: all,
    /// "unless they're mana abilities", or "mana abilities of this land"
    /// (605.1a); `life` is an additional life payment it adds ("cost an
    /// additional 1 life to activate", 119.4). Built with
    /// `StaticAbility::activation_cost_increase(..)`, narrowed by who
    /// activates them (`.activated_by(..)`) and by their targets
    /// (`.that_target(..)`).
    ActivationCostIncrease {
        sources: ObjectFilter,
        mana: ManaCost,
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        life: u32,
        /// Other costs it adds ("cost an additional \"Sacrifice a land\" to
        /// activate", rules 118.8, 602.2b), paid by whoever activates it.
        /// Written with `.plus_costs(..)`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        costs: Vec<Cost>,
        #[serde(default, skip_serializing_if = "WhichAbilities::is_included")]
        abilities: WhichAbilities,
        /// "Abilities ... that target [filter]" (rule 601.2f: determined
        /// after the targets are chosen, 601.2c): once per ability however
        /// many of its targets match; `None` for any ability.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        targeting: Option<ObjectFilter>,
        /// Whose activations it increases ("abilities your opponents
        /// activate", 602.2: relative to this ability's controller); `None`
        /// for anyone's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        activators: Option<Who>,
        /// "... to activate for each [color] mana symbol in their activation
        /// costs" (rules 107.4, 602.1a): all of it that many times. Written
        /// with `.for_each_symbol(..)`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        per_symbol: Option<crate::mana::Color>,
    },
    /// "[Spells matching the filter] cost an additional [costs] to cast [for
    /// each [color] mana symbol in their mana costs]" (rules 118.8, 601.2f):
    /// costs other than mana, for any caster; the filter is matched as for
    /// `CostIncrease`. With `per_symbol` they're paid that many times (107.4:
    /// a hybrid symbol of that color and another counts), by the card's mana
    /// cost whatever is paid instead of it (118.9c).
    SpellCostsAlso {
        spells: ObjectFilter,
        costs: Vec<Cost>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        per_symbol: Option<crate::mana::Color>,
    },
    /// "Black and/or red permanents and spells are colorless sources of
    /// damage" (rules 609.7, 105.2c): what asks about the source of damage
    /// those objects deal (protection, prevention, replacement effects) finds
    /// it colorless. The objects keep their colors: what asks about the
    /// object itself ("a red spell", targeting) isn't affected.
    ColorlessDamageSources { what: ObjectFilter },
    /// "Your devotion to each color and each combination of colors is
    /// increased by [n]" (rule 700.5a): added once to each devotion count
    /// its controller has. Read from the copiable values of the permanents
    /// they control (700.5a: devotion is calculated after copy effects and
    /// before other effects), so it holds even if the permanent loses its
    /// abilities.
    DevotionModifier(i32),
    /// "You may cast [filter] spells as though they had flash" (702.8; rule
    /// 609.4: only for casting them, they don't gain flash).
    CastAsThoughFlash { spells: ObjectFilter },
    /// "[Spells] [casters] cast may be cast without paying their mana
    /// costs" (rule 118.9: an alternative cost it allows; 601.3: it doesn't
    /// let a card be cast from a zone it couldn't be cast from otherwise).
    /// The spell is judged as it's being cast (601.3b), with `casters`
    /// relative to this ability's controller. On a spell by
    /// `Effect::NextSpellThisTurn` ("the next [filter] spell you cast this
    /// turn can be cast without paying its mana cost", 611.2f), it applies
    /// to that spell as it's cast. With `as_though_flash`, "... without
    /// paying their mana costs and as though they had flash" (rule 601.3c:
    /// a spell cast that way, and only that way, may be cast as though it
    /// had flash). Written with `StaticAbility::cast_without_paying_mana_cost`
    /// / `cast_without_paying_mana_cost_as_though_flash`.
    CastWithoutPayingManaCost {
        spells: ObjectFilter,
        casters: Who,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        as_though_flash: bool,
    },
    /// "You may play/cast [filter cards] [from exile / from the top of your
    /// library / from your hand without paying their mana costs]" while
    /// `condition` holds (rule 601.3 / 305.1); `once_per_type`: one card of
    /// each permanent type each turn.
    MayPlay {
        filter: ObjectFilter,
        cast_only: bool,
        free: bool,
        once_per_type: bool,
        condition: Option<Condition>,
        /// "By [costs] in addition to paying their other costs" (rules
        /// 601.3, 118.8): costs paid for a spell cast with this permission.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional_costs: Vec<Cost>,
        /// "If you cast a spell this way, pay life equal to its mana value
        /// rather than pay its mana cost" (rules 118.9, 118.9b): a spell
        /// cast with this permission is cast with
        /// `AlternativeCost::LifeEqualToManaValue`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        life_for_mana_value: bool,
        /// "If a spell cast this way would be put into a graveyard, exile it
        /// instead" (rules 614.1a, 400.7h).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        exiled_instead_of_graveyard: bool,
    },
    /// "Mana of any type can be spent to cast [filter] spells" (rules 118.14,
    /// 609.4b).
    AnyManaForSpells { spells: ObjectFilter },
    /// "You may spend mana as though it were mana of any color to cast
    /// [filter]" (rule 609.4b), the card judged where it's cast from: it
    /// doesn't pay for {C} (107.4c), unlike `AnyManaForSpells`.
    AnyColorForSpells { spells: ObjectFilter },
    /// "For one spell, you may spend mana as though it were mana of any type
    /// to pay that spell's mana cost" (rules 609.4b, 601.2h; additional
    /// costs are paid as always, an alternative cost isn't the mana cost,
    /// 118.9). Used by the first spell its controller casts with mana that
    /// couldn't pay for it otherwise; given for a while by a resolving
    /// effect, it ends there.
    AnyTypeForOneManaCost,
    /// "As this enters, it becomes your choice of [characteristics]" (rule
    /// 208.2b, a replacement effect 614.1c): the chosen option becomes part
    /// of its copiable values (707.2). With `by_coin_flip`, "as this
    /// enters, flip a coin; heads it enters as [options 0], tails as
    /// [options 1]" (rules 705.1-705.2): its controller flips instead of
    /// choosing; a copy entering flips its own coin, a permanent becoming
    /// a copy later copies the result (707.2).
    AsEntersBecomes {
        options: Vec<crate::effect::CharacteristicChanges>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        by_coin_flip: bool,
    },
    /// "As this enters, pay any amount of life. The amount you pay can't be
    /// more than [max]" (rules 607.2g, 614.12a: linked to the ability
    /// referring to "the life paid as it entered"), `max` computed just
    /// before it enters.
    AsEntersPayLife { max: Amount },
    /// "As this enters or is turned face up, [as-enters ability]" (rules
    /// 708.11, 614.1c): an `AsEntersBecomes` or `EntersAsCopy` whose choice
    /// is made as the permanent enters and again each time it's turned face
    /// up (while it's being turned, before anything triggers). Written with
    /// `StaticAbility::or_as_turned_face_up()`.
    AlsoAsTurnedFaceUp(Box<StaticAbility>),
    /// "Play with the top card of your library revealed" (rule 701.18c:
    /// "play" as in playing the game; 401.6: a
    /// revealed top card that stops being revealed and is revealed again
    /// is a new object).
    PlayWithTopCardRevealed,
    /// "Reveal the first card you draw each turn": a static ability its
    /// controller follows as they draw. Rules 603.11 / 607.2h: the
    /// `Trigger::revealed_this_way` abilities in the same paragraph are linked
    /// to it.
    RevealFirstDrawEachTurn,
    /// "You reveal each card you draw" (rule 701.20a: shown to every
    /// player as it's drawn); given to another player with `ForPlayers`
    /// ("the chosen player reveals each card they draw").
    RevealEachCardDrawn,
    /// "You draw cards from the bottom of your library rather than the top"
    /// (rule 121.1): every card this ability's controller draws. Still
    /// drawing: only which card it is changes.
    DrawFromBottom,
    /// "Counters remain on [this] as it moves to any zone other than
    /// [`except`]" (an exception to rule 122.2): every kind of counter, as
    /// it changes zones with this ability in the zone it leaves (as it last
    /// existed there): they're on the new object it becomes (400.7), and
    /// weren't put on it (122.6).
    CountersRemain {
        except: Vec<crate::target::FilterZone>,
    },
    /// "You may look at [objects matching the filter] any time", for this
    /// ability's controller, the filter judged for them with its source as
    /// "this": an exception to rule 708.5 ("face-down creatures your
    /// opponents control") or to rule 401.2 ("the top card of their
    /// library", as rule 401.5 allows for your own). Saves from before it
    /// covered libraries name it `MayLookAtFaceDown`.
    #[serde(alias = "MayLookAtFaceDown")]
    MayLookAt(ObjectFilter),
    /// "You play with your hand revealed" (rule 701.20a; Telepathy is the
    /// rules' example of it): every player sees the cards in your hand, an
    /// exception to 402.3; given to other players with `ForPlayers` ("your
    /// opponents play with their hands revealed").
    PlayWithHandRevealed,
    /// "You control [player]" (rules 724.1-724.9), said of the player who
    /// has this: they are controlled by the controller of the ability that
    /// gives it (`ForPlayers`: `StaticAbility::controls_player`), who makes
    /// every choice and decision the rules or an object let them make or
    /// tell them to (724.5) and sees what they see (724.4). Only control of
    /// the player changes (724.3), so an action still names the controlled
    /// player; `GameState::decides_for` says who chooses it.
    Controlled,
    /// "Note the mana value of each card as it's put into exile" (rule
    /// 202.3; `mechanics::noted_mana_value`): this permanent keeps the
    /// greatest of this turn, for `Amount::GreatestNotedThisTurn`.
    NotesManaValuesOfExiledCards,
    /// What a card says of its player's commander, which needs one to do
    /// anything (rule 903.3): it does nothing here (`mechanics::partner`).
    IfCommander(CommanderText),
    /// "You control [player] while they're searching their library" (rules
    /// 724.1, 701.23a): `Controlled` from when they start looking at their
    /// library to when they've found the cards (`GameState::searching`).
    ControlledWhileSearching,
    /// "While [player] is searching their library, they exile each card they
    /// find. You may play those cards for as long as they remain exiled, and
    /// you may spend mana as though it were mana of any color to cast them"
    /// (rules 614.1a, 601.3, 609.4b), said of the searching player: "you" is
    /// the controller of the ability that gives it (`ForPlayers`). Every
    /// card found is exiled, in whichever zones they search; the rest of
    /// the searching effect can't find those cards.
    FoundCardsExiled,
    /// "While voting, you get an additional vote", or with `optional` "you
    /// may vote an additional time" (rule 701.38d); each adds one.
    AdditionalVote { optional: bool },
    /// "You choose how [player] votes", said of the player who has this: the
    /// controller of the ability that gives it (`ForPlayers`:
    /// `StaticAbility::chooses_votes_of`) chooses what they vote for.
    VotesChosen,
    /// "You play with [those cards] revealed in your hand" (rule 701.20a):
    /// every player sees the cards in your hand matching the filter.
    PlayWithCardsRevealed(ObjectFilter),
    /// "You may reveal the first card you draw each turn as you draw it"
    /// (rule 121.9: the player sees the card before deciding,
    /// `Decision::RevealDrawn`). The linked `Trigger::revealed_this_way`
    /// triggers on a qualifying card.
    MayRevealFirstDrawEachTurn,
    /// "[Filter] spells can't be cast" (rule 601.3: an effect may prohibit
    /// casting; 101.2: the restriction wins over any permission).
    CantBeCast { spells: ObjectFilter },
    /// "You control enchanted permanent" (layer 2, rule 613.1b).
    GainControlOfAttached,
    /// "The monarch controls enchanted permanent" (layer 2, rules 613.1b,
    /// 726.1): nobody new while there's no monarch.
    MonarchControlsAttached,
    /// "If this card is in your opening hand, you may begin the game with
    /// it on the battlefield" (rule 103.6a), with the terms some cards add:
    /// "if you're not the starting player", "with a luck counter on it",
    /// "if you do, exile a card from your hand" (asked with
    /// `Decision::OpeningHand::exiling_for`). Build it with
    /// `StaticAbility::may_begin_game_on_battlefield()` and its `.with_..`
    /// builders. (Saved before it had terms, it was the unit variant's
    /// name alone, which still reads.)
    MayBeginGameOnBattlefield {
        /// "If you're not the starting player" (rule 103.1).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        not_starting_player: bool,
        /// "With [counters] on it" (rule 122.6: put on it as it begins
        /// the game there).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        counters: Vec<(CounterKind, u32)>,
        /// "If you do, exile [N] card(s) from your hand".
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        exile_from_hand: u32,
    },
    /// "[A card played with this object's `MayPlay`] gains [ability]" (rules
    /// 611.3d / 400.7b: an ability that functions on the battlefield, given
    /// with the permission, stays with the permanent the card becomes for
    /// as long as the effect says; with no duration, for the rest of the
    /// game).
    GrantToPlayedThisWay(Box<Ability>),
    /// "If you do, it [enters ... and] is [characteristics]" on a
    /// permission this object's `MayPlay` gives: the spell the card is cast
    /// as has these changes (The Tomb of Aclazotz's ruling), and so the
    /// permanent it becomes (400.7a); a land has them as it enters (rules
    /// 611.2e, 614.1c), so 614.12 sees them. For as long as it stays there
    /// (400.7).
    #[serde(alias = "PlayedThisWayEntersAs")]
    PlayedThisWayIs(crate::effect::CharacteristicChanges),
    /// "Spells you cast this way cost {N} less to cast" on a permission this
    /// object's `MayPlay` gives (rules 601.2f, 118.7a): only a spell cast by
    /// that permission. Given to a player together with the `MayPlay`
    /// (`Effect::GrantPlayerAbilities`), each such effect is its own
    /// permission, so two of them don't add up.
    PlayedThisWayCostsLess(u32),
    /// "If you cast a spell this way, you may cast it as though it had
    /// flash" (rules 601.3, 702.8a), of a spell cast with a permission this
    /// object's `MayPlay` gives, and only with that one: a spell cast by
    /// another permission, on its own terms (a life payment, 118.9), can't
    /// be.
    CastThisWayAsThoughFlash,
    /// "As this enters, choose a [filter]" (rule 614.12a): the chosen
    /// object's copiable values are noted then (`chosen_copy_values`).
    /// With `then`, an action on the chosen object follows at once, for the
    /// entering permanent's controller with the chosen object as
    /// `Name::CHOSEN` ("as this enters, put a phylactery counter on
    /// an artifact you control", 614.1c); it can't ask for a choice. With
    /// `optional`, "as this enters, you may [choose / return] a [filter]. If
    /// you do, ...": choosing nothing does nothing, `then` included. With a
    /// `count` above 1, "as this enters, you may put two [cards] ... If you
    /// do, ...": exactly that many different objects are chosen, all
    /// `Name::CHOSEN` (no copiable values are noted); with fewer
    /// candidates than that, none can be chosen (rule 118.3 by analogy:
    /// the action can't be done in part). With `any_number`, "as this
    /// enters, you may reveal any number of [cards]" (rule 107.1c): any
    /// number of different candidates, none included, all
    /// `Name::CHOSEN` for `then` (`count` is ignored).
    AsEntersChooseObject {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        then: Option<Box<Effect>>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
        #[serde(default = "one", skip_serializing_if = "is_one")]
        count: u32,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        any_number: bool,
    },
    /// "As this enters, [effect]" (rule 614.1c: a replacement effect
    /// performing an action as the permanent enters, before it's on the
    /// battlefield for any "enters" trigger): followed for its controller
    /// with it as "this", after its "as this enters" choices; it can't ask
    /// for a choice ("you lose life equal to your life total").
    AsEntersEffect { effect: Box<Effect> },
    /// "You may pay [cost] rather than pay the echo cost for [filter
    /// permanents]" (rules 702.30a, 118.9): as an echo trigger of a
    /// matching permanent asks its controller, who also controls this,
    /// to pay, `cost` is offered beside the echo cost (`ResolutionCost::
    /// OneOf`); paying it is paying the echo cost ("when its echo cost is
    /// paid" triggers), as paying an alternative cost is paying for the
    /// spell (118.9).
    AlternativeEchoCost {
        filter: ObjectFilter,
        cost: crate::effect::ResolutionCost,
    },
    /// "As this permanent transforms into [this face], [effect]" (rule
    /// 701.27i: applied while it transforms, not afterward), on the face it
    /// transforms into: followed for its controller with it as "this" by
    /// `double_faced::transform`, before "transforms into" triggers
    /// (701.27f). Entering transformed isn't transforming (712.11a). It
    /// can't ask for a choice.
    AsTransformsInto { effect: Box<Effect> },
    /// "As this permanent is turned face up, [effect]" (rule 708.11:
    /// applied while it's turned face up, not afterward): followed for its
    /// controller with it as "this" by `face_down::turn_up` once its
    /// copiable values have reverted, before "when this is turned face up"
    /// triggers (708.8).
    AsTurnedFaceUp { effect: Box<Effect> },
    /// "As this becomes attached to a creature, choose a [filter]" (rules
    /// 701.3a, 614.1c): its controller chooses as it becomes attached, by
    /// whatever attaches it, and the chosen object's copiable values are
    /// noted (`chosen_copy_values`, for `AttachedIsCopyOfChosen`: "a copy
    /// of the last chosen card"). With nothing to choose, the last choice
    /// stays.
    AsBecomesAttachedChooseObject { filter: ObjectFilter },
    /// "Enchanted creature is a copy of the chosen [object]" (a copy effect
    /// from a static ability, layer 1, 613.2a): rule 707.2c: the copiable
    /// values are those the chosen object had when the effect began.
    AttachedIsCopyOfChosen,
    /// "All instances of color words in the text of spells and permanents
    /// are changed to the chosen color word" (rules 612.1-612.2, 613.1c):
    /// the color chosen as this permanent entered. Applied in layer 3
    /// (`engine::text`), so it's read from the permanent's copiable values.
    ColorWordsBecomeChosen,
    /// "If you cast it any time a sorcery couldn't have been cast, [effect
    /// on the permanent it becomes] [at `at`]" alongside its "cast as
    /// though it had flash" (rule 603.7g: a delayed triggered ability the
    /// static ability creates when the player takes that action; its source
    /// is this object, its controller the player who cast it).
    DelayedIfCastWithoutSorceryTiming {
        at: crate::state::DelayedAt,
        effect: Box<crate::effect::Effect>,
    },
    /// "As this enters, exile any number of [filter]" (rule 614.13: a
    /// replacement effect modifying how it enters that moves other
    /// objects). 614.13a: neither it nor anything entering or leaving a zone
    /// with it can be chosen, so nothing is chosen twice. The cards are
    /// exiled with it, for its linked abilities (607.2a). `max`: "exile up
    /// to X" (X for this permanent, the spell's X, 107.3m). `then`: what it does as
    /// it enters with the cards exiled this way (`Name::EXILED`):
    /// "it enters with three +1/+1 counters on it for each card exiled
    /// this way" (614.1c, 122.6a). `min`: "exile an [instant or sorcery
    /// card]" (exactly that many with `max` the same): at least that many,
    /// or as many as there are (609.3).
    AsEntersExile {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<crate::effect::Amount>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min: Option<crate::effect::Amount>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        then: Option<Box<Effect>>,
    },
    /// "You may reveal this card from your opening hand. If you do, at the
    /// beginning of the first upkeep, [effect]" (rule 103.6b: its owner
    /// takes this action before the game begins; the card stays in hand):
    /// revealing it creates a delayed triggered ability (603.7) that
    /// triggers `at` ("at the beginning of the first upkeep", "at the
    /// beginning of your first main phase", "when each opponent casts their
    /// first spell of the game": the next time, as the reveal comes before
    /// the first turn). Build it with
    /// `StaticAbility::may_reveal_from_opening_hand` / `_at`.
    MayRevealFromOpeningHand {
        /// What it does then. Older saves call this field `at_first_upkeep`.
        #[serde(alias = "at_first_upkeep")]
        effect: Box<crate::effect::Effect>,
        /// When it triggers; states saved before it existed read the first
        /// upkeep.
        #[serde(default = "next_upkeep")]
        at: crate::state::DelayedAt,
    },
    /// "You may look at the top card of your library any time" (rule
    /// 401.5): purely informational for a client.
    MayLookAtTopOfLibrary,
    /// "As this permanent enters, choose a [creature type / color / card
    /// name / card type / basic land type]" (rule 614.12a: the choice is
    /// made as it enters). With `look_at_opponents_hand`, an opponent's hand
    /// is looked at first. `among`, if not empty, lists the answers allowed
    /// ("choose Elemental, Elf, Faerie, ...", "a card type other than
    /// creature"), by name. With `among_opponents_hands`, "each opponent
    /// reveals their hand; you choose the name of a [kind] card revealed
    /// this way" (rules 701.20a, 614.12a): the names allowed are those of
    /// the revealed cards of the kind (with none, nothing is chosen).
    AsEntersChoose {
        kind: EnterChoiceKind,
        look_at_opponents_hand: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        among: Vec<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        among_opponents_hands: bool,
        /// "An opponent chooses" (rule 614.12a), not its controller.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        by_opponent: bool,
        /// "Choose two abilities from among first strike, vigilance, and
        /// lifelink" (rules 607.2d, 614.12a), for `EnterChoiceKind::
        /// AnchorWord`: what each option chooses, a permanent's abilities
        /// under `Condition::AnchorWordChosen` having the effect. Built with
        /// `Ability::as_enters_choose_abilities`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        abilities: Vec<Vec<Keyword>>,
    },
    /// "As this enters, choose a card type shared among two [of these]"
    /// (rules 614.12a, 205.2a): as `AsEntersChoose` of a card type, among
    /// those at least two objects matching `of` have, as it enters (with
    /// none, nothing is chosen; with one, it's that one).
    AsEntersChooseSharedCardType { of: ObjectFilter },
    /// "As this Equipment becomes attached to [an object matching `to`],
    /// choose a [color]" (rules 701.3a, 607.2d): its controller chooses each
    /// time it becomes attached to one, however it does, and before it is
    /// (the choice can't be responded to); "the last chosen color" is read
    /// as what an "as this enters" choice named (`chosen_color`). Attaching
    /// it to what it's already attached to does nothing (701.3b).
    AsBecomesAttachedChoose {
        to: ObjectFilter,
        kind: EnterChoiceKind,
    },
    /// "You may have this permanent enter as a copy of [an object matching
    /// `of`], except [exceptions]. When you do, [then]" (rules 614.1c, 707.5):
    /// a replacement effect applied as it enters, before any other "as this
    /// enters" choice (707.6). The copied values, with the exceptions
    /// (707.9b), become its copiable values (613.2a); `then` is a reflexive
    /// trigger (603.12) whose `Objects::Triggering` is the copied object.
    EntersAsCopy {
        of: ObjectFilter,
        except: CopyExceptions,
        then: Option<Box<Effect>>,
    },
    /// "You may exert this creature as it attacks" (rule 701.43d): an
    /// optional cost to attack (508.1g) of the creature that has it, named
    /// in the declaration (`GameAction::DeclareAttackers::exert`); its
    /// linked "when you do" (607.2h) is `Trigger::exerted_as_it_attacks`.
    /// With a condition ("if this creature hasn't been exerted this turn")
    /// it's inside `Conditional` (`mechanics::exert`).
    MayExertAsItAttacks,
    /// "This permanent enters under the control of [the player chosen as it
    /// enters]" (rules 614.1c, 614.12, 110.2: a replacement effect on how
    /// it enters): with `Ability::as_enters_choose(EnterChoiceKind::Opponent)`,
    /// "an opponent of your choice".
    EntersUnderChosenPlayersControl,
    /// "You don't lose the game for having 0 or less life" (rule 101.1: an
    /// exception to the state-based action of 704.5a only; the others, and
    /// an effect saying you lose, still apply).
    NoLossForZeroLife,
    /// "All morph costs cost {N} more" (rules 702.37a, 118.7): turning a
    /// permanent face up for its morph cost, megamorph included (702.37b),
    /// whoever does it; not casting it face down.
    MorphCostIncrease(u32),
    /// "[Ability]. [Player] may [pay costs] for that player to ignore this
    /// effect until end of turn" (rule 116.2d, a special action): `ability`
    /// functions while `who` doesn't ignore its source. `who` is the one
    /// player it affects: the enchanted creature's controller, or "you" or
    /// an opponent in an ability about that player; "any player may pay"
    /// (`EachPlayer`) has each ignore it for themselves
    /// (`GameState::player_cant`). For abilities read
    /// through `GameState::active_statics` (restrictions, "can't"s), not
    /// ones the layers apply. All of a source's such abilities are one
    /// effect, ignored together.
    MayIgnore {
        ability: Box<StaticAbility>,
        who: crate::effect::PlayerRef,
        costs: Vec<Cost>,
    },
    /// "Permanents can't phase in" (rules 702.26a, 702.26c, 101.2: while
    /// it functions, phased-out permanents stay phased out in their
    /// controllers' untap steps).
    PermanentsCantPhaseIn,
    /// "As an additional cost to cast [spells], you may pay N life. Those
    /// spells cost [mana] less to cast if you paid life this way. This
    /// effect reduces only the amount of [color] mana you pay" (rules 118.8
    /// / 601.2b: an optional additional cost of the spells this ability's
    /// controller casts matching `spells`, chosen with
    /// `AdditionalCost::LifeForReduction` naming this permanent; 601.2f /
    /// 118.7: paying it reduces the total cost by `mana`'s colored symbols
    /// only, never generic mana). Each such permanent offers its own,
    /// paid separately.
    OptionalLifeForReduction {
        spells: ObjectFilter,
        life: u32,
        mana: ManaCost,
    },
    /// "As an additional cost to cast [spells], you may pay any amount of
    /// mana. If you do, that [permanent] enters with that many additional
    /// [counter] counters on it" (rules 118.8 / 601.2b: an optional
    /// additional cost of the spells this ability's controller casts
    /// matching `spells`, any amount of generic mana announced as it's
    /// cast, chosen with `AdditionalCost::ManaForCounters` naming this
    /// permanent; 601.2f: added to the total cost; 614.1c / 122.6: the
    /// permanent the spell becomes enters with that many counters, while
    /// this ability still applies, 611.3a). Each such permanent offers its
    /// own, paid separately.
    OptionalManaForCounters {
        spells: ObjectFilter,
        counter: crate::object::CounterKind,
    },
    /// "Players can't pay life or sacrifice nonland permanents to cast
    /// spells or activate abilities" (rules 101.2, 118.3, 119.4b): with
    /// `life`, no nonzero amount of life can be paid as part of the total
    /// cost of a spell or an activated ability; with `sacrifice`, no
    /// permanent matching it (as it last existed, 603.10a) can be
    /// sacrificed to pay one; `mana_abilities`: mana abilities' costs too
    /// (605.1a; otherwise only abilities that aren't mana abilities).
    /// Phyrexian mana is a life cost too, paid with life (107.4f). Paying
    /// 0 life still works (119.4b), and costs paid as an effect
    /// resolves aren't affected. Build it with
    /// `StaticAbility::players_cant_pay_for_costs`.
    PlayersCantPayForCosts {
        life: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sacrifice: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        mana_abilities: bool,
    },
    /// "Players can't cast spells from [zones matching the filter]"
    /// (rule 101.2: a restriction wins over a permission).
    /// With `casters`, only those players ("other players can't cast spells
    /// from their graveyards"). Written with `StaticAbility::cant_cast_from`
    /// / `cant_cast_from_by`.
    CantCastFrom {
        filter: ObjectFilter,
        #[serde(default = "Who::any", skip_serializing_if = "Who::is_any")]
        casters: Who,
    },
    /// "You may play lands and cast spells from other players' graveyards as
    /// though those cards were in your graveyard" (rules 609.4, 601.3,
    /// 305.1): whatever lets this ability's controller play a card from
    /// their own graveyard (flashback, "you may cast this card from your
    /// graveyard", "you may play lands from your graveyard") does so for a
    /// card in another player's. It lets them do nothing else with it (its
    /// other abilities are still its owner's to activate).
    PlayFromOtherGraveyardsAsYours,
    /// "If this card is in a graveyard, effects from spells named [name]
    /// count it as a card named [name]" (rule 201.2): only what such a spell
    /// asks about the name of a card in a graveyard; for anything else its
    /// name is its own.
    CountedAsNamed { name: String },
    /// An ability that functions while cards are drafted (rule 905.2: "draft
    /// this card face up", "note its name") or before the game begins (rule
    /// 607.2n: "before you shuffle your deck to start the game"), or that only
    /// reads what was noted then. Our games don't begin with a draft, so it
    /// does nothing, but the object has it: it isn't one "with no
    /// abilities" (rule 113.1).
    RefersToTheDraft,
    /// "You have no maximum hand size" (rule 402.2).
    NoMaximumHandSize,
    /// "You may look at an additional N cards each time you surveil"
    /// (rule 701.25a): its controller's surveils look at N more cards (the
    /// surveil is still the number printed: "whenever you surveil" and
    /// "surveil N" read it). The "may" is no choice the engine asks:
    /// looking at more cards only widens the surveil's outcomes (the extra
    /// cards may all go back on top in their order), so the cards are
    /// always looked at. Written with
    /// `StaticAbility::surveil_looks_at_additional(n)`.
    SurveilLooksAtAdditional { count: u32 },
    /// "You have [shroud / hexproof / hexproof from X / protection from
    /// X]": a keyword ability its controller has (rule 113.1b). Rules
    /// 702.18a (shroud: no spell or ability can target you), 702.11c
    /// (hexproof: your opponents' can't), 702.11d (hexproof from [quality]:
    /// your opponents' [quality] spells and abilities from [quality]
    /// sources can't), 702.16b / 702.16e (protection: spells and abilities
    /// from sources of that quality can't target you, and their damage to
    /// you is prevented). A filter's "this" is the object with this static
    /// ability ("protection from the chosen card name").
    YouHave(Box<Ability>),
    /// "Your opponents and creatures your opponents control with hexproof
    /// can be the targets of spells and abilities you control as though
    /// they didn't have hexproof" (rule 702.11e: "hexproof from" abilities
    /// included): for players `players` describes and objects matching
    /// `objects`, both relative to this ability's controller.
    TargetAsThoughNoHexproof { players: Who, objects: ObjectFilter },
    /// "[Permanents] can be the target of spells and abilities [players]
    /// control as though [they] didn't have shroud" (rules 609.4, 702.18a),
    /// for this ability's controller, objects matching `objects` for them.
    TargetAsThoughNoShroud { objects: ObjectFilter },
    /// "While [an opponent] is choosing targets as part of casting a spell
    /// they control or activating an ability they control, that player must
    /// choose at least one [filter] if able" (rule 601.2c, and 602.2b: the
    /// targets are chosen so that as many such effects as possible are
    /// obeyed). Triggered abilities, copies and changed targets aren't
    /// affected; the number of targets is announced first, so it makes
    /// nobody choose more of them. Both relative to this ability's
    /// controller.
    MustTargetIfAble { players: Who, what: ObjectFilter },
    /// "[Filter] can't be the target of [`spells`] spells [or abilities
    /// from `abilities` sources]" (rules 115.1, 601.2c / 602.2b / 603.3d:
    /// a target must be one the rules and effects allow; 101.2: the
    /// restriction wins). Unlike hexproof it holds against every player's
    /// spells, and losing hexproof doesn't remove it. `spells` is matched
    /// against the targeting spell, `abilities` against the source of the
    /// targeting ability (`None`: abilities aren't restricted), both for
    /// this ability's controller with its source as "this" ("spells your
    /// opponents control", "enchanted creature").
    CantBeTargeted {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spells: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        abilities: Option<ObjectFilter>,
    },
    /// "[Players and] [permanents] can't be the targets of spells or
    /// activated abilities" (rules 115.1a, 115.1c): `what` (and `players`,
    /// relative to this ability's controller); triggered abilities still
    /// may (115.1d).
    NotTargetedBySpellsOrActivatedAbilities {
        what: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        players: Option<Who>,
    },
    /// "[Filter] can't be enchanted by [`by`] Auras" ("can't be enchanted by
    /// other Auras"): rule 303.4c, one of the "other applicable effects"
    /// on what an Aura may enchant. Such an Aura spell can't target it
    /// (303.4a), an Aura can't become attached to it (701.3a, 303.4f), and
    /// one attached to it goes to its owner's graveyard (704.5m). Both
    /// filters are judged for this ability's controller with its source as
    /// "this" ("enchanted land", "other Auras"). With `keeps_attached`,
    /// "this effect doesn't remove Auras already attached".
    CantBeEnchanted {
        filter: ObjectFilter,
        by: ObjectFilter,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        keeps_attached: bool,
    },
    /// "[Players] can't gain control of [filter]" (rules 101.2, 613.1b): an
    /// effect that would give one of them control of such a permanent
    /// another player controls doesn't.
    CantGainControl { what: ObjectFilter, who: Who },
    /// "You can't choose [anything but `allowed`] as this spell's target as
    /// you cast it" (rule 601.2c: a restriction on the targets announced
    /// while casting it; once cast, only its target requirements are
    /// checked, 608.2b). Judged for its caster.
    CastTargetRestriction { allowed: ObjectFilter },
    /// "This permanent can't have more than N [kind] counters on it" (rule
    /// 122.4: the excess is removed as a state-based action, 704.5r).
    MaxCounters { counter: CounterKind, max: u32 },
    /// "[Filter] can't be the target of spells that can target only
    /// [subtype]s or of abilities that can target only [subtype]s" (rules
    /// 115.1, 601.2c, 602.2b): those whose every target, in every mode
    /// (700.2), has to have the subtype.
    CantBeTargetedByWhatTargetsOnly {
        filter: ObjectFilter,
        subtype: String,
    },
    /// "Attacking doesn't cause [filter] to tap" (an exception to rule
    /// 508.1f), for creatures its controller attacks with.
    AttackingDoesntTap { filter: ObjectFilter },
    /// "If this [permanent] leaves the battlefield, this effect continues
    /// until end of turn" (an exception to rule 611.3b): `effect`, that of
    /// another of its static abilities, goes on for its last controller.
    ContinuesUntilEndOfTurn { effect: Box<StaticAbility> },
    /// "[Filter] lose [keyword] and can't have or gain [keyword]" (rule
    /// 113.11).
    CantHaveKeyword {
        filter: ObjectFilter,
        keyword: Keyword,
    },
    /// "[Filter planeswalkers] aren't put into their owners' graveyards for
    /// having 0 loyalty": an exception to the state-based action of rule
    /// 704.5i.
    NotPutIntoGraveyardForZeroLoyalty { filter: ObjectFilter },
    /// "If this creature's power is negative, it assigns combat damage as
    /// though its power were positive": an exception to rule 510.1a (it
    /// assigns combat damage equal to the absolute value of its power).
    AssignsCombatDamageAsThoughPowerPositive,
    /// "You choose [which creatures block and] how [creatures your opponents
    /// control] block" (rule 509.1): this ability's controller declares the
    /// blockers of each defending player who is their opponent (the latest
    /// such effect's player, if several). The declaration must still be
    /// legal (509.1a-c), and a cost to block stays the defending player's to
    /// pay or refuse (509.1d-f).
    ChoosesOpponentsBlocks,
    /// "While you're searching your library, you may cast this card from
    /// your library" (rules 113.6, 608.2g): works in its owner's library.
    CastWhileSearchingLibrary,
    /// "Instead of declaring blockers, each defending player chooses any
    /// number of creatures they control and divides them into ... piles ...
    /// Assign each pile to a different one of those attacking creatures at
    /// random" (an exception to rule 509.1). Written with
    /// `Effect::this_turn_only`.
    BlockersInRandomPiles,
    /// "You choose which creatures attack" (rule 508.1a), of an opponent's
    /// creatures: they still choose what each attacks and pay any costs.
    /// Written with `Effect::this_turn_only`.
    ChoosesOpponentsAttackers,
    /// "The attacking player chooses how each creature blocks each combat"
    /// (rule 509.1): as `ChoosesOpponentsBlocks`, but for the active player,
    /// whoever controls this ability.
    AttackingPlayerChoosesBlocks,
    /// "[Players / You] skip [their / your] [step]" (rules 614.1b, 614.10):
    /// the step is replaced with nothing.
    SkipStep { who: Who, step: crate::turn::Step },
    /// "You may choose not to untap [this permanent] during your untap
    /// step" (rule 502.3: the active player determines which permanents
    /// untap; `Decision::UntapStep`).
    MayChooseNotToUntap,
    /// "[Who] can't untap more than N [filter permanents] during their
    /// untap steps" (rule 502.3): the active player chooses which of them
    /// untap. `who` is relative to this ability's controller (`Any`:
    /// "players").
    UntapLimit {
        who: Who,
        filter: ObjectFilter,
        max: u32,
    },
    /// "[Who] chooses [one of `types`] during their untap step. That player
    /// can untap only permanents of the chosen type this step" (rule
    /// 502.3; the choice is part of `Decision::UntapStep`).
    UntapOnlyChosenType {
        who: Who,
        types: Vec<crate::card::CardType>,
    },
    /// "If you would begin your turn, you may skip that turn instead. If you
    /// do, [then]" (rules 614.10, 614.10b: `then` is the first thing that
    /// happens in the next turn that actually occurs); "while this is
    /// tapped" is a condition on it (`Ability::as_long_as`).
    MaySkipTurn { then: Box<crate::effect::Effect> },
    /// "This Equipment can be attached only to [filter]" (rules 301.5c,
    /// 701.3a-b, 704.5n): attaching it to anything else does nothing, and
    /// once what it's attached to stops matching it becomes unattached.
    AttachOnlyTo(ObjectFilter),
    /// "If a player would begin an extra turn, that player skips that turn
    /// instead" (rules 500.7, 614.1b, 614.10): every player's extra turns
    /// are skipped as they would begin; a skipped turn never begins.
    /// "If an opponent would ..." is this `ForPlayers` of opponents.
    SkipExtraTurns,
    /// On an instant or sorcery spell: "put [it] into your hand instead of
    /// into your graveyard as it resolves" (rules 608.2n, 614.1a): its owner
    /// puts the card into their hand as it finishes resolving; a spell that
    /// doesn't resolve (countered, 701.6a) still goes to the graveyard.
    /// Usually granted to "the next [spell] you cast this turn"
    /// (`Effect::NextSpellThisTurn`, 611.2f).
    ToHandAsItResolves,
    /// "If you would begin your [step], you may skip that step instead. If
    /// you do, [then]" (rules 614.10, 614.10b: `then` is the first thing
    /// that happens in the next step or phase that actually occurs).
    MaySkipStep {
        step: crate::turn::Step,
        then: Box<crate::effect::Effect>,
    },
    /// "You may activate loyalty abilities of [filter permanents] you
    /// control on any player's turn any time you could cast an instant"
    /// (an exception to rule 606.3's timing; the once-each-turn limit
    /// still applies).
    LoyaltyAbilitiesAtInstantSpeed { filter: ObjectFilter },
    /// "You may activate the loyalty abilities of [filter permanents]
    /// [`times`] times each turn rather than only once" (an exception to
    /// rule 606.3's once each turn). Several don't add up: the highest
    /// counts. A player has it until end of turn from "... twice this turn"
    /// (`Effect::GrantPlayerAbilities`, 611.2c: it covers permanents that
    /// come under their control later).
    LoyaltyActivationsEachTurn { filter: ObjectFilter, times: u32 },
    /// "For each [filter permanent] you control, you may activate one of
    /// its loyalty abilities once this turn as though none of its loyalty
    /// abilities have been activated this turn" (an exception to rule
    /// 606.3): one more loyalty activation of each, on top of the limit.
    /// Unlike `LoyaltyActivationsEachTurn` each instance adds one. A player
    /// has it until end of turn (`Effect::GrantPlayerAbilities`, 611.2c: it
    /// covers permanents that come under their control later).
    AdditionalLoyaltyActivation { filter: ObjectFilter },
    /// "[Filter creatures] can attack as though they didn't have defender"
    /// (rules 609.4, 702.3b).
    AttackAsThoughNoDefender { filter: ObjectFilter },
    /// "[Filter creatures] can attack [players who ...] as though they didn't
    /// have defender" (rules 609.4, 702.3b, 508.1b): only a player, not a
    /// planeswalker or battle, for whom the condition holds, that player
    /// being "you" in it, as in `Restriction::CantAttackPlayerUnless`.
    AttackPlayersAsThoughNoDefender {
        filter: ObjectFilter,
        players: crate::effect::Condition,
    },
    /// "Tapped creatures [matching the filter] can block as though they were
    /// untapped" (rules 509.1a, 609.4): only their being tapped is
    /// overlooked; whatever else stops them blocking still does.
    BlockAsThoughUntapped { filter: ObjectFilter },
    /// "You may activate abilities of [filter creatures] you control as
    /// though those creatures had haste" (rules 302.6, 602.5a: their {T}
    /// and {Q} abilities ignore summoning sickness; attacking doesn't).
    ActivateAsThoughHaste { filter: ObjectFilter },
    /// "[Filter creatures] can attack as though [they] had haste" (rules
    /// 302.6, 702.10b): attacking ignores summoning sickness; their {T}
    /// and {Q} abilities don't. With `defending`, only when attacking those
    /// players (relative to this ability's controller) and planeswalkers
    /// they control ("can attack your opponents and planeswalkers your
    /// opponents control as though those creatures had haste", 508.1b).
    AttackAsThoughHaste {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        defending: Option<Who>,
    },
    /// "[Filter creatures] assign combat damage equal to their toughness
    /// rather than their power" (an exception to rule 510.1a).
    AssignCombatDamageByToughness { filter: ObjectFilter },
    /// "Lethal damage dealt to [filter creatures] is determined by their
    /// power rather than their toughness" (rules 120.6, 704.5g, 702.19b):
    /// wherever lethal damage is checked, power stands for toughness; a
    /// creature with 0 or less power needs at least 1 damage (ruling).
    LethalDamageByPower { filter: ObjectFilter },
    /// "You may have [filter creatures] assign [their] combat damage as
    /// though [they] weren't blocked" (an exception to rule 510.1c): a
    /// blocked attacker's controller may assign all its combat damage to
    /// the player or planeswalker it's attacking instead
    /// (`Decision::AssignCombatDamage::as_though_unblocked`). With `forced`
    /// the choice was made once, as the effect began ("you may have
    /// creatures you control assign their combat damage this turn as though
    /// they weren't blocked", chosen on resolution): every blocked matching
    /// attacker then assigns all its combat damage that way, and none to
    /// its blockers. Written with `StaticAbility::as_though_unblocked` /
    /// `as_though_unblocked_forced`.
    AssignCombatDamageAsThoughUnblocked {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        forced: bool,
    },
    /// "You may assign [filter creatures'] combat damage divided as you
    /// choose among defending player and/or any number of creatures they
    /// control" (an exception to rules 510.1b-c): an attacker's controller
    /// may, blocked or not (`Decision::AssignCombatDamage::divided_among`),
    /// unless it would assign no combat damage (blocked with no creature
    /// blocking it now and no trample, 510.1c, or attacking nothing any
    /// more, 506.4c).
    DivideCombatDamageAmongDefenders { filter: ObjectFilter },
    /// "If [filter creature] is unblocked, you may have it assign its combat
    /// damage to a creature defending player controls" (an exception to rule
    /// 510.1b): all of it, to one creature
    /// (`Decision::AssignCombatDamage::undivided`).
    AssignUnblockedDamageToACreature { filter: ObjectFilter },
    /// "You may tap [filter permanents] for mana", ones others control
    /// (rules 602.2 / 602.1b, 106.12): "you" may activate their mana
    /// abilities with {T} in the cost as though you controlled them, and so
    /// pay the costs, make the choices and get the mana (602.2a, 109.5). With
    /// `spells_only`, "spend this mana only to cast spells" (106.6).
    TapForMana {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        spells_only: bool,
    },
    /// "Rather than the attacking player, you assign the combat damage of
    /// each creature attacking you" (an exception to rule 510.1): its
    /// controller answers `Decision::AssignCombatDamage` for them. What a
    /// creature's own controller "may" do with its damage stays theirs
    /// (109.5; `EffectChoice::AssignItsDamageYourself`).
    AssignCombatDamageOfYourAttackers,
    /// What [filter creatures] count for when tapped to pay these costs
    /// (rule 609.4: "as though"; each applies only to the costs named):
    /// "[they] crew Vehicles and saddle Mounts using [their] toughness
    /// rather than [their] power" / "station permanents using their
    /// toughness" (`using_toughness`, rule 702.184c), "[they] saddle Mounts
    /// and crew Vehicles as though [their] power were N greater"
    /// (`power_bonus`), "as though [their] power were tripled"
    /// (`power_times`). Rule 609.4a: several apply together (toughness,
    /// then each multiple, then each bonus). Built with
    /// `StaticAbility::crews_and_saddles_using_toughness`,
    /// `crews_and_saddles_as_though_power_greater`,
    /// `stations_and_crews_as_though_power_multiplied` and
    /// `stations_using_toughness`. Saved before it covered crew and saddle,
    /// it was `StationsUsingToughness { filter }`, which still loads as the
    /// station-using-toughness form.
    #[serde(alias = "StationsUsingToughness")]
    CountsForTapCosts {
        filter: ObjectFilter,
        #[serde(default = "TapCost::station_only")]
        costs: Vec<TapCost>,
        #[serde(default = "yes")]
        using_toughness: bool,
        #[serde(default)]
        power_bonus: i32,
        #[serde(default = "one", skip_serializing_if = "is_one")]
        power_times: u32,
    },
    /// "You don't lose unspent [type] mana as steps and phases end" (rule
    /// 106.4: an exception to the pool emptying), for mana of this type, or
    /// all mana with `None`; for the players `who` names relative to its
    /// controller ("players don't lose unspent mana": `Any`).
    KeepUnspentMana {
        mana: Option<crate::mana::ManaType>,
        #[serde(default = "Who::you", skip_serializing_if = "Who::is_you")]
        who: Who,
    },
    /// "[A player] losing unspent mana causes that player to lose that much
    /// life" (rule 106.4), as a step or phase ends or by an effect: at the
    /// same time, and once however many abilities say so. Mana that becomes
    /// another type instead isn't lost.
    UnspentManaCostsLife { who: Who },
    /// These events can't happen (rules 101.2, 614.17): "[who] can't gain
    /// life", "[filter] spells can't be countered", "[filter] can't enter
    /// the battlefield". Judged before what would replace the event: one
    /// that can't happen isn't replaced (614.17a), nor offered as a choice or
    /// a cost (614.17b). Several where one sentence forbids several ("your
    /// life total can't change": neither gained nor lost, 119.7-119.8).
    /// Written with its builders (`StaticAbility::cant_gain_life(..)`, ...).
    Cant(Vec<ProposedEvent>),
    /// "[Combat] damage [by `from` sources] [to `to` permanents] can't be
    /// prevented [or dealt instead to another permanent or player]" (rules
    /// 615.12: prevention effects still apply but prevent none of it; 120.2a;
    /// 101.2, 614.9). The filters are judged as the damage would be dealt;
    /// `None`: any source, anything. Written with
    /// `StaticAbility::damage_cant_be_prevented()`,
    /// `combat_damage_cant_be_prevented()`,
    /// `combat_damage_from_cant_be_prevented(..)`,
    /// `damage_from_cant_be_prevented(..)`.
    DamageCantBePrevented {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        combat_only: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        or_redirected: bool,
    },
    /// "All damage [dealt by `from` sources] is dealt as though its source
    /// had [keyword]" (rules 120.3, 702.80a: "as though it had wither",
    /// damage to a creature becomes -1/-1 counters, 120.3d): the damage
    /// results read the keyword as the source's own (wither, infect,
    /// deathtouch, lifelink), without the source gaining it. `from`, judged
    /// for this ability's controller as the damage is dealt; `None`: every
    /// source. `to`: only damage dealt to that player (rule 702.90b: "all
    /// damage is dealt to you as though its source had infect"), judged for
    /// this ability's controller; `None`: damage to anything.
    DamageDealtAsThoughSourceHad {
        keyword: Keyword,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<Who>,
    },
    /// "The legend rule doesn't apply to [filter permanents]" (rule 704.5j:
    /// they're left out when the rule looks for legendary permanents with
    /// the same name), the filter judged for this ability's controller.
    LegendRuleDoesntApply { filter: ObjectFilter },
    /// "Each power-up ability of permanents you control can be activated an
    /// additional time" (rule 702.193a: an exception to "activate this
    /// ability only once").
    PowerUpAdditionalActivation,
    /// "Unlock costs you pay cost {amount} less" (rules 116.2m / 709.5e:
    /// an unlock cost; 118.7a: a reduction of its generic mana, never
    /// below {0}), for the controller's unlocks.
    UnlockCostReduction { amount: u32 },
    /// "As long as the top card of your graveyard is a [filter] card, this
    /// permanent has the full text of that card and has the text [with]"
    /// (rules 612.6, 613.1c, 404.2): that card's name, mana cost, colors,
    /// types, abilities, power and toughness, with these abilities after
    /// them. A text change (layer 3): later ones apply to the new text, and
    /// the permanent's copiable values stay its own (707.2).
    HasFullTextOfTopGraveyardCard {
        filter: ObjectFilter,
        with: Vec<Ability>,
    },
    /// "Buyback costs cost {amount} less" (rules 702.27a, 118.7a): the
    /// generic mana in the buyback cost of each spell, whoever casts it,
    /// never below {0} and never the rest of what the spell costs.
    BuybackCostReduction { amount: u32 },
    /// "[Blitz] costs you pay cost {amount} less" (rules 118.7a, 118.9): the
    /// generic mana in the cost of each spell its controller casts for that
    /// keyword's alternative cost, never below {0} and never the rest of
    /// what the spell costs.
    AlternativeCostReduction {
        cost: crate::action::AlternativeCost,
        amount: Amount,
    },
    /// "[Power-up / Exhaust] abilities of [filter permanents] cost {amount}
    /// less to activate" / "ninjutsu abilities you activate cost {1} less
    /// to activate" (rules 702.193a / 702.177a / 702.49a, 602.2b, 118.7a: a
    /// reduction of the generic mana in the cost), for the controller's
    /// activations, the filter judged with each ability's source as the
    /// object ("of other permanents you control"; a card in hand for
    /// ninjutsu: `ObjectFilter::in_zone(FilterZone::Any)`). Saved before exhaust as
    /// `PowerUpCostsLess`, which loads as power-up's.
    #[serde(alias = "PowerUpCostsLess")]
    KeywordAbilitiesCostLess {
        #[serde(default)]
        keyword: ActivatedKeyword,
        filter: ObjectFilter,
        amount: u32,
        /// "... for each [filter permanent] you control": `amount` times
        /// the number of matching objects (judged for this ability's
        /// controller); `None`: `amount` once.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        for_each: Option<ObjectFilter>,
    },
    /// "[Filter permanents] can [keyword] twice during each of your turns
    /// rather than once" (rule 602.5b: an exception to "activate only once
    /// each turn"): their `keyword` abilities with that restriction may be
    /// activated `times` times each turn (with a `Conditional` "during
    /// your turn" around it).
    KeywordAbilitiesMoreTimesEachTurn {
        keyword: ActivatedKeyword,
        filter: ObjectFilter,
        times: u32,
    },
    /// "During your turn, as long as you haven't activated an exhaust
    /// ability this turn, you may activate exhaust abilities as though they
    /// haven't been activated": the controller may activate their `keyword`
    /// abilities that say "activate only once" again (rule 702.177a's
    /// "activate only once" is what it lifts). The condition is a
    /// `StaticAbility::Conditional` around it; rule 702.177b ("haven't
    /// begun to activate") is judged by `mechanics::exhaust`.
    ActivateAsThoughNotActivated { keyword: ActivatedKeyword },
    /// "Foretelling cards from your hand costs {N} less and can be done on
    /// any player's turn" (rules 702.143a, 116.2h, 118.7a): for this
    /// ability's controller, the {2} foretelling costs is reduced by
    /// `costs_less` (never below {0}), and with `any_turn` they may
    /// foretell whenever they have priority.
    Foretelling {
        costs_less: u32,
        any_turn: bool,
        /// "The first card you foretell each turn costs {0} to foretell".
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        first_free: bool,
    },
    /// Storied (rule 702.195a): "Any time you control three or more
    /// permanents that are artifacts, Sagas, and/or legendary and you don't
    /// have an enduring story, you have an enduring story for the rest of
    /// the game" (`mechanics::storied`).
    Storied,
    /// Ascend on a permanent (rule 702.131b): "Any time you control ten or
    /// more permanents and you don't have the city's blessing, you get the
    /// city's blessing for the rest of the game" (`mechanics::ascend`).
    Ascend,
    /// Tribute N (rule 702.104a): "As this creature enters, choose an
    /// opponent. That player may put an additional N +1/+1 counters on it
    /// as it enters" (`mechanics::tribute`).
    Tribute(u32),
    /// Riot (rule 702.136a): "You may have this permanent enter with an
    /// additional +1/+1 counter on it. If you don't, it gains haste."
    /// Answered as an "as this enters" choice (`EnterChoiceKind::Riot`),
    /// once for each instance (702.136b), granted ones included
    /// (`mechanics::riot`).
    Riot,
    /// Unleash's first ability (rule 702.98a): "You may have this permanent
    /// enter with an additional +1/+1 counter on it." Answered as an "as
    /// this enters" choice (`EnterChoiceKind::Unleash`), once for each
    /// instance (`mechanics::unleash`).
    Unleash,
    /// "This creature enters with your choice of a [A] counter or a [B]
    /// counter on it" / "your choice of two different counters on it from
    /// among [A], [B] and [C]" (rules 614.1c, 614.12, 122.1b): `count`
    /// different kinds among `options`, each chosen as it enters
    /// (`EnterChoiceKind::Counter`). Built with
    /// `Ability::enters_with_counter_choice`. With `repeats`, "for each
    /// [thing], your choice of a [A] or [B] counter": a kind may be chosen
    /// again.
    EntersWithCounterChoice {
        options: Vec<crate::object::CounterKind>,
        #[serde(deserialize_with = "crate::effect::amount_or_number")]
        count: Amount,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        repeats: bool,
    },
    /// Amplify N (rule 702.38a): "As this object enters, reveal any number
    /// of cards from your hand that share a creature type with it. This
    /// permanent enters with N +1/+1 counters on it for each card revealed
    /// this way" (`mechanics::amplify`), once for each instance (702.38b).
    Amplify(u32),
    /// "If this would enter, [sacrifice / discard] `count` [`filter`]
    /// instead. If you do, put it onto the battlefield. If you don't, put it
    /// into its owner's graveyard" (rule 614.1a; "you may", with
    /// `optional`; `mechanics::enters_only_if`). Written with
    /// `Ability::enters_only_if_you_sacrifice` and
    /// `enters_only_if_you_may_discard`.
    EntersOnlyIf {
        action: EntryAction,
        filter: ObjectFilter,
        #[serde(deserialize_with = "crate::effect::amount_or_number")]
        count: Amount,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
    },
    /// "As this enters, sacrifice any number of [filter]" (rules 614.1c,
    /// 614.13: `Decision::EnterSacrificing`, `mechanics::devour`). What was
    /// sacrificed is remembered (`Quantity::Devoured`).
    /// `counters_each`: "it enters with that many +1/+1 counters on it":
    /// that many for each. `becomes_their_total`: "this creature's power
    /// becomes the total power of those creatures and its toughness becomes
    /// their total toughness", as each last existed, part of its copiable
    /// values from then on (613.2a, 707.2).
    AsEntersSacrifice {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        counters_each: u32,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        becomes_their_total: bool,
    },
    /// Devour [quality] N (rules 702.82a, 702.82c): "As this object enters,
    /// you may sacrifice any number of [quality] permanents. This permanent
    /// enters with N +1/+1 counters on it for each permanent sacrificed this
    /// way" (`Decision::EnterSacrificing`, `mechanics::devour`).
    Devour { filter: ObjectFilter, per: u32 },
    /// "[Filter permanents] entering the battlefield don't cause abilities
    /// to trigger" (rules 603.6a / 101.1: the effect overrides the check
    /// of that event against every trigger condition, 603.2). Replacement
    /// effects on how they enter still apply (603.6d). Build it with
    /// `StaticAbility::entering_doesnt_trigger(..)`.
    EnteringDoesntTrigger {
        filter: ObjectFilter,
        /// "... don't cause abilities of [sources] to trigger": only the
        /// triggered abilities of permanents matching it (judged for this
        /// ability's controller with its source as "this": "permanents
        /// your opponents control") are kept from triggering; `None`: every
        /// ability.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sources: Option<ObjectFilter>,
    },
    /// "[Filter creatures] dying don't cause abilities to trigger" (rules
    /// 700.4, 603.6c, 101.1: the effect overrides the check of a creature
    /// going from the battlefield to a graveyard against every trigger
    /// condition, 603.2). The creature is judged as it last existed on the
    /// battlefield. Leaves-the-battlefield abilities look back in time
    /// (603.10a), so this ability stops them if its source was on the
    /// battlefield before the event (it dies at the same time, itself
    /// included); an ability that triggers on a card being put into a
    /// graveyard "from anywhere" doesn't look back, so only a source still
    /// on the battlefield stops it, and never the dying card's own (the
    /// Hushbringer rulings). Replacement effects still apply (603.6d).
    /// Build it with `StaticAbility::dying_doesnt_trigger(..)`.
    DyingDoesntTrigger { filter: ObjectFilter },
    /// "Ward abilities of [filter permanents] don't trigger" (rules 702.21a,
    /// 101.1: the effect overrides the trigger check, 603.2, of those
    /// permanents' ward abilities, `TriggeredAbility::ward`).
    WardDoesntTrigger { filter: ObjectFilter },
    /// "Coins [who] flip come up heads and [they] win those flips" (rule
    /// 705.3: the stated results are used, not the actual ones). "The first
    /// time you flip one or more coins each turn" is this under the
    /// condition that you haven't flipped coins this turn
    /// (`EventFilter::flipped_coins`), judged as the coins are flipped.
    CoinsComeUpHeads { who: Who },
    /// "If [who] would flip a coin, instead [they] flip two coins and
    /// ignore one" (rules 614.1a, 705): each coin of several is flipped
    /// twice, all the flips seen before choosing; where the two differ, its
    /// flipper chooses which one counts.
    CoinsFlippedTwice { who: Who },
    /// "Each [filter] spell that would cost less than N mana to cast costs N
    /// mana to cast" (rule 601.2f): applied after every increase and
    /// reduction; the mana added is generic. Judged for this ability's
    /// controller with its source as "this", whoever casts the spell.
    MinimumTotalMana { spells: ObjectFilter, mana: u32 },
    /// "You may activate equip abilities any time you could cast an instant"
    /// (rules 702.6a, 602.5d).
    EquipAtInstantSpeed,
    /// "Any time you could mulligan and this card is in your hand, you may
    /// exile all the cards from your hand, then draw that many cards" (rule
    /// 103.5b): answered to `Decision::Mulligan` with this card
    /// (`GameAction::ChooseObjects`), after which its player decides again.
    MayExileHandWhenDecidingToMulligan,
    /// "[Who] skip each combat phase" (rule 500.11): the whole phase, an
    /// additional one included.
    SkipCombatPhases { who: Who },
    /// Space sculptor (rule 702.158a; `mechanics::sector`).
    SpaceSculptor,
    /// "If [who] would roll one or more dice, instead roll that many dice
    /// plus one and ignore [the lowest roll / one you choose]" (rules
    /// 614.1a, 706.6; `mechanics::dice`). With `next_time`, "the next time
    /// [who] would roll one or more dice this turn", on an ability a player
    /// has until end of turn (`Effect::player_gets`), which ends then
    /// (611.2a).
    #[serde(alias = "RollExtraDieIgnoringLowest")]
    RollExtraDie {
        who: Who,
        #[serde(default)]
        ignoring: crate::mechanics::dice::IgnoredRoll,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        next_time: bool,
    },
    /// Rules 706.2, 706.2a: what "you" may do to the result of a die once
    /// you've rolled it: "if you would roll one or more six-sided dice,
    /// instead roll them and you may exchange one result with [...]", or
    /// "after you roll a die, you may [cost]. If you do, increase or
    /// decrease the result by 1" (`mechanics::dice`).
    ChangesRolls {
        /// Only of dice with this many sides.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sides: Option<u32>,
        change: crate::mechanics::dice::RollChange,
        /// Paid for each change, with nothing to name for it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cost: Option<Cost>,
        /// "Do this only once each turn" (rule 603.2h).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        once_each_turn: bool,
    },
    /// "[Player] can't venture into the dungeon more than once each turn"
    /// (rules 701.49, 101.2): a player's static (given with `ForPlayers`).
    CantVentureMoreThanOnceEachTurn,
    /// "Damage isn't removed from [filter permanents] during cleanup
    /// steps" (an exception to rule 514.2's removal of all marked damage).
    DamageNotRemovedDuringCleanup { filter: ObjectFilter },
    /// "Untap [filter permanents] during each other player's untap step"
    /// (rule 502.3: the untap step's untapping, extended by the effect to
    /// these permanents of a player who isn't the active player).
    UntapDuringOtherPlayersUntapSteps { filter: ObjectFilter },
    /// "During your next untap step, as you untap your permanents, return
    /// [these] to [their] owner's hand" (rule 502.3), as an effect's rule
    /// (`Effect::rule_about`) through that step
    /// (`ForAsLongAs::ThroughNextUntapStep`): they're returned as part of
    /// that turn-based action, tapped or not, whether or not they'd untap.
    ReturnsToHandAsYouUntap { what: ObjectFilter },
    /// "You may discard this card any time you could cast an instant" (rule
    /// 116.2e): a special action its owner may take with the card in their
    /// hand while they have priority; not an activated ability.
    MayDiscardThis,
    /// "You draw a card during each opponent's draw step" (rule 504.1: the
    /// draw step's turn-based draw, extended to this ability's controller
    /// in each opponent's draw step; not a triggered ability).
    DrawsDuringOpponentsDrawSteps,
    /// "If a triggered ability of [an object matching `sources`] triggers,
    /// that ability triggers an additional time" (rule 603.2d: determine how
    /// many times it triggers, then it triggers that many times; each such
    /// effect adds one). With `cause`, only if an event matching it caused
    /// the ability to trigger ("if a permanent entering the battlefield
    /// causes a triggered ability of a permanent you control to trigger":
    /// `EventFilter::enters(..)`, which also covers the zone change that
    /// put it there; "if a creature dying causes ...":
    /// `EventFilter::dies(..)`). `sources` may name emblems
    /// (`ObjectFilter::emblem()`, rule 114.4). Rule 603.2d: it applies only
    /// to abilities the object has, not to delayed or reflexive triggered
    /// abilities they create. Rule 603.10a: an object leaving the
    /// battlefield looks back, so its own such ability applies to its own
    /// leaves-the-battlefield abilities.
    TriggersAdditionalTime {
        sources: ObjectFilter,
        /// Saved states before this field wrote `"entering": true` for
        /// "a permanent entering the battlefield causes".
        #[serde(
            default,
            alias = "entering",
            deserialize_with = "cause_or_entering",
            skip_serializing_if = "Option::is_none"
        )]
        cause: Option<EventFilter>,
    },
    /// "[This] has all activated [and triggered] abilities of [objects
    /// matching `from`]" (rule 613.1f: an ability-adding effect, layer 6),
    /// the filter judged for this object's controller with it as "this"
    /// ("Elf cards in your graveyard", "the last chosen card"). Rule 607.5:
    /// linked abilities gained together are linked on this object. A
    /// keyword that is an activated ability (equip, cycling, craft, ...:
    /// `mechanics::activated_form`) is an activated ability too (602.1).
    /// With `once_each_turn`, "you may activate each of those abilities
    /// only once each turn" (602.5b): each is gained with that restriction.
    /// With `to`, the objects matching it have them instead ("creatures you
    /// control with +1/+1 counters on them have all activated abilities of
    /// all creature cards exiled with [this]"), both filters judged for
    /// this object's controller with this object as "this"; a gained
    /// ability's "this creature" is the object that has it (113.6, 607.1).
    /// Built with `StaticAbility::has_abilities_of`, then
    /// `.activated_only_once_each_turn()` / `.given_to(..)`. With
    /// `protection` (and not `activated`), "[has] each protection ability
    /// of [them]" (rules 613.1f, 702.16: "as long as a card exiled with
    /// [this] has protection, equipped creature has [it]"):
    /// `StaticAbility::has_protection_abilities_of`. With `loyalty_only`,
    /// "has all loyalty abilities of [them]" (rules 613.1f, 606.2):
    /// `StaticAbility::has_loyalty_abilities_of`; one it already has isn't
    /// gained again (606.3: a permanent's loyalty abilities share one
    /// activation each turn, so a duplicate changes nothing), which also
    /// keeps two such objects from feeding each other copies (613.8b).
    HasAbilitiesOf {
        from: ObjectFilter,
        #[serde(default = "yes", skip_serializing_if = "is_yes")]
        activated: bool,
        #[serde(default)]
        triggered: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        protection: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        once_each_turn: bool,
        /// With `keywords`: "and landwalk" (rule 702.14c: every landwalk
        /// ability of theirs, of any land type).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        landwalk: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        loyalty_only: bool,
        /// "[Has] each [keyword] ability of [them]" (rules 613.1f, 702.1:
        /// "if a creature card with flying was exiled with [this], it has
        /// flying"): their abilities that are one of these keywords, a
        /// variant included (702.11d: hexproof from [quality] is a hexproof
        /// ability). `StaticAbility::has_keyword_abilities_of`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        keywords: Vec<Keyword>,
        /// "Except for loyalty abilities" (rule 606.2).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        except_loyalty: bool,
        /// "Except mana abilities" (rule 605.1a).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        except_mana: bool,
        /// "You may spend mana as though it were mana of any color to
        /// activate those abilities" (rule 609.4b): each is gained with
        /// `ActivatedAbility::any_color_mana`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        any_color_mana: bool,
    },
    /// "[This]'s base power [and toughness] is equal to [amount]" (rule
    /// 613.4b: an effect setting power and/or toughness, layer 7b), for the
    /// object that has it, computed as the layers apply. Rule 604.3a: not a
    /// characteristic-defining ability (it's gained, or sets only one).
    SetsBasePowerToughness {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        power: Option<Amount>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        toughness: Option<Amount>,
    },
    /// "You may pay [cost] rather than pay the [keyword] cost of [the
    /// first] [keyword] ability you activate [each turn]" (rule 118.9: an
    /// alternative cost, chosen with `AlternativeCost::Allowed`): equip
    /// (702.6a), power-up (702.193a) or cycling ("you may pay {0} rather
    /// than pay cycling costs", 702.29a: the discard isn't part of the
    /// cycling cost). Write it with
    /// `StaticAbility::alternative_activation_cost`; `first_each_turn`
    /// (`.first_each_turn()`): "of the first equip ability you activate each
    /// turn", "of the first card you cycle each turn". Saved before it
    /// covered cycling, it was `EquipAlternativeCost`.
    #[serde(alias = "EquipAlternativeCost")]
    AlternativeActivationCost {
        #[serde(default = "KeywordAbility::equip")]
        keyword: KeywordAbility,
        cost: ManaCost,
        first_each_turn: bool,
    },
    /// "[Once each turn,] you may pay [cost] rather than pay the mana cost
    /// for [spells] you cast" (rule 118.9: an alternative cost, chosen with
    /// `AlternativeCost::Allowed`, 601.2b; 118.9a: the spell's only one).
    /// `spells` is matched against the card being cast, in the zone it's
    /// cast from ("from exile": `ObjectFilter::card_in_exile()`), with this
    /// ability's controller, its only caster, as "you"; with
    /// `once_each_turn`, this permanent allows it for one spell each turn.
    SpellAlternativeCost {
        spells: ObjectFilter,
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        once_each_turn: bool,
        /// Whose spells it's for: "a spell, its controller may ..." is
        /// `Who::Any`.
        #[serde(default = "Who::you", skip_serializing_if = "Who::is_you")]
        casters: Who,
        /// What an {X} in `cost` is ("pay {X} ..., where X is that spell's
        /// mana value"): computed with the spell as the object it applies to
        /// (`Quantity::ManaValueOf(Objects::This)` is the spell's).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_is: Option<Amount>,
        /// The parts of the alternative cost that aren't mana (rule 118.9:
        /// "you may collect evidence 10 rather than pay the mana cost",
        /// `cost` then being {0}), named in the payment like additional
        /// costs and paid only with it. "This" in them is the spell
        /// ("discard a card that shares a color with that spell").
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        other: Vec<Cost>,
        /// "If you cast a spell this way, you may cast it as though it had
        /// flash" (rule 601.3c): only when it's cast for this cost.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        as_though_flash: bool,
    },
    /// "Equip abilities you activate [that target (filter)] cost {N} less
    /// to activate" (rules 702.6a, 602.2b / 601.2f / 118.7a: a reduction
    /// of the generic mana in the equip ability's cost, never below {0}),
    /// judged once the target is chosen: `targeting` is matched against
    /// the equip ability's target with this ability's controller as "you"
    /// and its source as "this" ("that target this creature"), and
    /// `equipment` against the Equipment whose equip ability it is, the
    /// same way ("this Equipment's equip abilities").
    EquipCostReduction {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        targeting: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        equipment: Option<ObjectFilter>,
        amount: u32,
    },
}

/// Modifications a copy effect makes as part of the copying process (rule
/// 707.9b): "except its name is ..., it's a 4/4, and it's a [type] in
/// addition to its other types". The final values are copiable values.
#[derive(
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub struct CopyExceptions {
    /// "A copy of [that card]", of a card that may have become a permanent
    /// or a spell since (rules 707.2, 400.7, 712.8a): what's copied is the
    /// card it is, front face up (`GameState::card_it_is`), not what that
    /// permanent or spell is a copy of, transformed into or cast as. For
    /// `Effect::BecomeCopy`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub of_card: bool,
    pub name: Option<String>,
    /// Base power and toughness; rule 707.9d: a characteristic-defining
    /// ability of the original that defines them isn't copied.
    pub power_toughness: Option<(i32, i32)>,
    /// Rules 707.9b / 608.2h: "except its power is equal to [amount] and its
    /// toughness is equal to [amount]": `power_toughness` computed once, as
    /// the copy effect applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power_toughness_amounts: Option<Box<(crate::effect::Amount, crate::effect::Amount)>>,
    /// Rule 707.9b: "its power and toughness are equal to this creature's
    /// power and toughness": the copy's base power and toughness are its
    /// own copiable values' (719.3b: a prototyped one's are the
    /// prototype's), not the copied object's; 707.9d: a P/T-defining
    /// ability of the original isn't copied.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own_power_toughness: bool,
    /// Card types "in addition to its other types".
    pub add_types: Vec<crate::card::CardType>,
    /// Subtypes "in addition to its other types".
    pub add_subtypes: Vec<String>,
    /// "Except it's a [Human Mercenary Villain creature]" (not "in addition
    /// to its other types", rule 205.1a): these card types replace the
    /// copied ones, and the subtypes that belong to none of the new types
    /// go with the old ones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_types: Option<Vec<crate::card::CardType>>,
    /// And these subtypes replace the copied ones (rule 205.1a).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_subtypes: Option<Vec<String>>,
    /// "Except it's legendary" (rules 707.9b, 205.4b: the copy gains the
    /// supertype and keeps the others).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add_supertypes: Vec<crate::card::Supertype>,
    /// "And it isn't legendary" (707.9b: a modification of the copiable
    /// values).
    #[serde(default)]
    pub not_legendary: bool,
    /// Rules 707.9e-f: "it enters with an additional [counter] on it if
    /// it's a [card type]" / "if you control that creature": an additional
    /// effect that applies only if its condition holds.
    #[serde(default, deserialize_with = "copy_counters_or_by_type")]
    pub counters_if: Vec<(CopyCountersIf, CounterKind, u32)>,
    /// Rule 707.9c: "except it doesn't copy that creature's color".
    #[serde(default)]
    pub keep_color: bool,
    /// Rule 707.9b: "except that the copy is red": these colors replace the
    /// copied ones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_colors: Option<Vec<crate::mana::Color>>,
    /// Rules 707.9b / 105.3: "it's red in addition to its other colors":
    /// these colors join the copied ones.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add_colors: Vec<crate::mana::Color>,
    /// Rule 707.9a: "and it has [ability]".
    #[serde(default)]
    pub add_abilities: Vec<Ability>,
    /// Rule 707.9b: "except it doesn't have [keyword]" / "except for its
    /// epic ability" (702.50a): these keywords aren't copied.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub without_keywords: Vec<Keyword>,
    /// Rule 707.9b: "except it loses [keyword ability]" ("and loses
    /// soulbond"): no ability that is an instance of these is copied, both
    /// halves of soulbond included (702.95a).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub without_keyword_abilities: Vec<KeywordAbility>,
    /// Rules 707.9a / 707.9f: "and, if it's a creature, it ... has
    /// changeling": abilities it gains only if its condition on the copy
    /// holds (`CopyCountersIf::CopyIs` / `Always`; judged with the copy's
    /// other exceptions applied).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add_abilities_if: Vec<(CopyCountersIf, Ability)>,
    /// Rule 707.9b: "it has no mana cost" (embalm 702.128a, eternalize):
    /// the copy's mana cost is none (its mana value 0, 202.3a).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_mana_cost: bool,
    /// Rules 614.1c / 707.9e / 110.5b: "you may have this permanent enter
    /// tapped as a copy of ...": an additional effect of entering as a copy
    /// (`StaticAbility::EntersAsCopy`), so it enters tapped only if it
    /// copies something (it never becomes tapped).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub enters_tapped: bool,
    /// "If you do, it gains [haste] until end of turn" (rules 614.1c,
    /// 611.2a): the abilities it has as it enters as a copy
    /// (`StaticAbility::EntersAsCopy`) until then, which aren't among its
    /// copiable values (707.2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub until_end_of_turn: Vec<Ability>,
    /// Rules 611.2b / 708.8: "until this creature is turned face down, it
    /// becomes a copy of ...": the copy effect ends as the permanent is
    /// turned face down (`GameObject::copy_until_turned_face_down`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub until_turned_face_down: bool,
    /// Rules 707.9b / 306.5b: "has starting loyalty N": the copy's printed
    /// loyalty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starting_loyalty: Option<u32>,
    /// Rules 707.9e / 122.6a: "the token enters with [N] [kind] counters on
    /// it", N computed as the token is created (608.2h: "half that many,
    /// rounded down"), or "[this permanent] enters [as a copy] with X
    /// additional [kind] counters" (`StaticAbility::EntersAsCopy`, N
    /// computed as it enters, X the spell's, 107.3m);
    /// `CopyExceptions::entering_with`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enters_with: Vec<(CounterKind, crate::effect::Amount)>,
    /// Rules 707.9e / 122.6a: "it enters with additional counters on it
    /// equal to the same number and kinds of counters the copied permanent
    /// has on it": an additional effect of the copy effect, the counters
    /// the copied object has as the copy becomes a copy (as it enters, so
    /// "enters with counters" abilities see them); `with_copied_counters`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub copied_counters: bool,
    /// Rule 707.9b: exceptions that apply only when their condition holds
    /// ("except if this creature was embalmed, the token has no mana
    /// cost, it's white, and it's a Zombie in addition", 702.128b),
    /// applied after the others; `CopyExceptions::except_if`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub except_if: Vec<(CopyCountersIf, CopyExceptions)>,
}

impl CopyExceptions {
    /// These exceptions as they apply now: the amounts in them computed
    /// (rule 608.2h) by `amount`.
    pub(crate) fn computed(&self, amount: impl Fn(&crate::effect::Amount) -> i32) -> Self {
        let mut now = self.clone();
        if let Some(pt) = now.power_toughness_amounts.take() {
            now.power_toughness = Some((amount(&pt.0), amount(&pt.1)));
        }
        now
    }
    /// "It enters with additional counters on it equal to the same number
    /// and kinds of counters the copied permanent has on it" (rules 707.9e,
    /// 122.6a).
    pub fn with_copied_counters(mut self) -> Self {
        self.copied_counters = true;
        self
    }

    /// "The token enters with [amount] [kind] counters on it" (rules
    /// 707.9e, 122.6a).
    pub fn entering_with(mut self, kind: CounterKind, amount: crate::effect::Amount) -> Self {
        self.enters_with.push((kind, amount));
        self
    }

    /// "Except if [condition], [exceptions]" (rule 707.9b): `except`
    /// applies too when `condition` holds.
    pub fn except_if(mut self, condition: CopyCountersIf, except: CopyExceptions) -> Self {
        self.except_if.push((condition, except));
        self
    }
}

/// When a copy effect's additional counters apply (rule 707.9e: an
/// additional effect of the copy effect, not a copiable value).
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
pub enum CopyCountersIf {
    /// Rule 707.9f: "if it's a [card type]": the permanent, as the copy
    /// effect without that exception would make it, has the type, by its
    /// own static abilities or another effect too (614.12).
    CopyIs(crate::card::CardType),
    /// "If you control that creature": the copied object matches the
    /// filter, judged for the copy's controller as it becomes a copy.
    Copied(ObjectFilter),
    /// No condition: "except it enters with an additional +1/+1 counter on
    /// it" (rule 707.9e).
    Always,
    /// "If this creature was embalmed" (rule 702.128b): the copy is a
    /// token a resolving embalm ability created.
    Embalmed,
}

/// `CopyExceptions::counters_if`, or its older form keyed by a card type
/// alone (in saved states): a type is `CopyCountersIf::CopyIs`.
fn copy_counters_or_by_type<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<(CopyCountersIf, CounterKind, u32)>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum ConditionOrType {
        Type(crate::card::CardType),
        Condition(CopyCountersIf),
    }
    let entries: Vec<(ConditionOrType, CounterKind, u32)> = Vec::deserialize(d)?;
    Ok(entries
        .into_iter()
        .map(|(c, counter, n)| {
            let c = match c {
                ConditionOrType::Type(t) => CopyCountersIf::CopyIs(t),
                ConditionOrType::Condition(c) => c,
            };
            (c, counter, n)
        })
        .collect())
}

/// What a `StaticAbility::Restriction` forbids or requires.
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
#[walk(node = restriction)]
pub enum Restriction {
    CantBlock,
    CantAttackOrBlock,
    CantBeBlocked,
    /// "Can't be blocked by [filter]" (509.1b).
    CantBeBlockedBy(ObjectFilter),
    /// "Attacks each combat if able" (508.1d).
    AttacksEachCombatIfAble,
    /// "All creatures able to block [this creature] do so" (rule 509.1c):
    /// a requirement on each creature that could block it.
    AllAbleToBlockDoSo,
    /// "Can block an additional N creatures each combat": an exception to
    /// rule 509.1a's one attacker per blocker. N is computed for the
    /// restriction's controller with its source as "this" as blockers are
    /// declared ("an additional creature for each Equipment attached to
    /// this creature"); a saved plain number reads as a fixed N. Written
    /// with `Restriction::block_additional(n)` for a fixed N.
    BlockAdditional(#[serde(deserialize_with = "crate::effect::amount_or_number")] Amount),
    /// "Doesn't untap during its controller's untap step" (502.3): never
    /// another player's untap step.
    DoesntUntap,
    /// "Must be blocked [by a creature matching the filter] if able" (rule
    /// 509.1c; by any creature: `Restriction::must_be_blocked_if_able`): one
    /// requirement, obeyed only by such a creature blocking
    /// it; the filter is judged for the restriction's controller with its
    /// source as "this".
    MustBeBlockedByIfAble(ObjectFilter),
    /// "Must be blocked by N or more creatures if able" (rule 509.1c): one
    /// requirement, obeyed only by a declaration in which at least N
    /// creatures block it; fewer obey nothing. "Must be blocked if able, and
    /// must be blocked by two or more creatures if able" is this and
    /// `must_be_blocked_if_able`.
    MustBeBlockedByAtLeastIfAble(u32),
    /// "No more than N creatures can attack [this planeswalker] each
    /// combat" (rule 508.1c: a restriction on the declaration of
    /// attackers), on the permanent being attacked.
    MaxAttackersEachCombat(u32),
    /// "Can't attack" (rule 508.1c: a restriction on declaring attackers;
    /// "can't attack unless ..." is this under `StaticAbility::Conditional`).
    CantAttack,
    /// "Can't attack [you]" (rule 508.1c): can't be declared attacking a
    /// player `Who` describes, relative to the restriction's controller
    /// (a planeswalker isn't a player, 508.1b); with `or_planeswalkers`,
    /// "... or planeswalkers [you] control", nor a planeswalker such a
    /// player controls (a battle may still be attacked).
    CantAttackPlayer {
        who: Who,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        or_planeswalkers: bool,
    },
    /// "Can't attack a player unless [condition about that player]" (rule
    /// 508.1c): as `CantAttackUnlessDefendingPlayer`, the attacked player
    /// being "you" in the condition, but only for attacking the player: a
    /// planeswalker or battle may be attacked whatever its controller or
    /// protector did.
    CantAttackPlayerUnless(crate::effect::Condition),
    /// "May attack only [players and planeswalkers]" (rule 508.1c): it can't
    /// be declared attacking a battle.
    CantAttackBattles,
    /// "Each player may attack only the nearest opponent in the chosen
    /// direction and planeswalkers controlled by that opponent" (rule
    /// 508.1c), on the creatures that attack: with a direction chosen for
    /// the restriction's source, such a creature can't attack anything
    /// else, a battle included. With none chosen it says nothing.
    AttacksOnlyInChosenDirection,
    /// "Can't attack [planeswalkers matching the filter]" (rule 508.1c: a
    /// restriction on what each may be declared attacking, 508.1b), the
    /// filter matched against the planeswalker or battle attacked, for the
    /// restriction's controller with its source as "this" ("can't attack
    /// Jaces you control"). Players, and the permanents it doesn't match,
    /// may still be attacked.
    CantAttackPermanent(ObjectFilter),
    /// "Attacks [a player other than you] if able" (rule 508.1d: one
    /// requirement, obeyed only by attacking a player `Who` describes,
    /// relative to the restriction's controller): when it can attack such a
    /// player without a cost it must; attacking a planeswalker or battle
    /// instead doesn't obey it, and it asks nothing when no such player can
    /// be attacked for free.
    AttacksPlayerIfAble(Who),
    /// "Attacks [a player `whom` describes] this turn if able" (rule
    /// 508.1d): required until it has once been declared as an attacker
    /// (attacking such a player) since the effect began, so not again in an
    /// additional combat phase. Written with
    /// `Restriction::attacks_this_turn_if_able()` or
    /// `Restriction::attacks_player_this_turn_if_able(who)`.
    AttacksThisTurnIfAble {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        whom: Option<Who>,
        /// How many events of the turn came before the effect
        /// (`History::this_turn`), noted as it begins.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        since: Option<u32>,
    },
    /// "Can't be blocked by more than N creatures" (rule 509.1b: a
    /// restriction on the declaration of blockers as a whole).
    MaxBlockers(u32),
    /// "Can't block [creatures matching the filter]" (rule 509.1b), the
    /// filter matched against the attacker ("can't block creatures you
    /// control", "can't block non-Spirit creatures"). "Can block only
    /// creatures with [quality]" is `Restriction::can_block_only`.
    CantBlockCreatures(ObjectFilter),
    /// "Can't become untapped" (rules 701.26b, 101.2: the "can't" wins over
    /// anything that would untap it, the untap step, an effect or a {Q}
    /// cost, which then can't be paid).
    CantBecomeUntapped,
    /// "Can't phase out" (rules 702.26b, 101.2: the "can't" wins over its
    /// own phasing, an effect that would phase it out, and phasing out
    /// indirectly with what it's attached to, 702.26g).
    CantPhaseOut,
    /// "Can't crew Vehicles" (rules 702.122a, 101.2) / "can't saddle
    /// Mounts" (702.171a): it can't be tapped to pay that cost.
    CantTapFor(TapCost),
    /// "Can't be sacrificed" (rules 701.21a, 101.2: the "can't" wins over
    /// any instruction to sacrifice it, which then does nothing to it; it
    /// can't be chosen to be sacrificed, nor pay a sacrifice cost).
    CantBeSacrificed,
    /// "Can't be beamed up" (rule 702.196b): its controller can't return
    /// it to its owner's hand to pay a beam me up cost.
    CantBeBeamedUp,
    /// "Can't attack unless at least N other [filter] creatures attack"
    /// (rule 508.1c: a restriction judged on the declaration as a whole):
    /// "can't attack alone" (506.5) is one other creature, "can't attack
    /// unless a creature with greater power also attacks" one other
    /// creature with greater power. `others` is judged for the
    /// restriction's controller with its source as "this".
    CantAttackUnlessOthersAttack {
        at_least: u32,
        others: ObjectFilter,
    },
    /// "Can't block unless at least N other [filter] creatures block" (rule
    /// 509.1b, the declaration as a whole): "can't block alone" (506.5) is
    /// one other creature.
    CantBlockUnlessOthersBlock {
        at_least: u32,
        others: ObjectFilter,
    },
    /// "Can only attack alone" (rules 506.5, 508.1c): if it attacks, it's
    /// the only creature declared as an attacker.
    AttacksOnlyAlone,
    /// "Can't be blocked except by N or more creatures" (rule 509.1b: a
    /// restriction on the declaration of blockers as a whole).
    MinBlockers(u32),
    /// "Can't be blocked unless all creatures defending player controls
    /// block it" (rule 509.1b: a restriction on the declaration of
    /// blockers as a whole): a declaration blocking it is legal only if
    /// every creature the blocking player controls blocks it.
    CantBeBlockedUnlessAllBlock,
    /// "Blocks [this turn / each combat] if able" (rule 509.1c: a
    /// requirement): it blocks some attacking creature if it can.
    BlocksIfAble,
    /// "Blocks [each attacking creature / that creature] if able" (rule
    /// 509.1c): one requirement for each attacker matching the filter it
    /// could block.
    BlocksEachIfAble(ObjectFilter),
    /// "Can't be regenerated" (rule 701.19c): regeneration shields aren't
    /// applied to it.
    CantBeRegenerated,
    /// "Can't be destroyed by lethal damage unless lethal damage dealt by a
    /// single source is marked on it" (an exception to rule 704.5g).
    LethalDamageOnlyFromOneSource,
    /// "Assigns no combat damage" (an exception to rule 510.1a): it assigns
    /// none, and so deals none (510.2).
    AssignsNoCombatDamage,
    /// "Its activated abilities [with {T} in their costs] can't be
    /// activated" (rules 602.5, 101.2: a prohibited ability can't even begin
    /// to be activated), mana abilities included; with `activators`, only by
    /// those players, relative to the restriction's controller ("your
    /// opponents can't activate abilities of artifacts, creatures, or
    /// enchantments"). In a static ability the filter covers sources in any
    /// zone unless it names one (113.6). Written with
    /// `StaticAbility::cant_be_activated` and its refinements, or
    /// `Restriction::abilities_cant_be_activated`.
    AbilitiesCantBeActivated {
        /// Only abilities with {T} in their activation costs (107.5).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tap_cost_only: bool,
        #[serde(default = "Who::any", skip_serializing_if = "Who::is_any")]
        activators: Who,
        /// Which abilities, by kind ("unless they're mana abilities",
        /// "loyalty abilities").
        #[serde(default, skip_serializing_if = "WhichAbilities::is_included")]
        abilities: WhichAbilities,
    },
    /// "Can block any number of creatures" (an exception to rule 509.1a's
    /// one attacker per blocker).
    BlockAnyNumber,
    /// "Can't attack unless defending player [condition]" (rule 508.1c):
    /// "... is poisoned" (122.1f), "... controls an Island"
    /// (`Restriction::cant_attack_unless_defending_player_controls`). The condition is judged with the
    /// defending player as "you" (the controller of the planeswalker or
    /// battle's protector it would attack, 506.2) and the restriction's
    /// source as "this".
    CantAttackUnlessDefendingPlayer(Condition),
    /// "Attacks if able if [a filter creature] attacks" (rule 508.1d: a
    /// requirement that applies only when its condition is met by the
    /// declaration itself): when any creature matching the filter (judged
    /// for the restriction's controller with its source as "this") is
    /// declared as an attacker, this creature attacks if able. "If a
    /// creature an opponent controls attacks, all creatures that opponent
    /// controls attack if able" gives every such creature this
    /// requirement.
    AttacksIfAbleIfAnyAttacks(ObjectFilter),
    /// "Attacks [that planeswalker] if able" (rule 508.1d: a requirement):
    /// if it can attack a planeswalker matching the filter (judged for the
    /// restriction's controller, with its source as "this": "attacks
    /// Gideon if able" from Gideon's effect is `ObjectFilter::attached_self`),
    /// it attacks one.
    AttacksPlaneswalkerIfAble(ObjectFilter),
    /// "Is goaded" (rule 701.15b): a designation of the permanent for as long
    /// as the effect lasts, by the restriction's controller. It attacks each
    /// combat if able and attacks a player other than that player if able
    /// (508.1d: two requirements for each player it's goaded by, 701.15c-d).
    /// "Goad [it]" is `Effect::goad` (`mechanics::goad`).
    Goaded,
    /// "Can't be turned face up" (rules 708.7, 101.2: the "can't" wins over
    /// the special action, whatever cost it would pay, 116.2b, and over an
    /// effect turning it face up, 708.8).
    CantBeTurnedFaceUp,
    /// "Can't become suspected" (rules 701.60a, 101.2: the "can't" wins
    /// over any instruction to suspect it, which then does nothing to it).
    CantBecomeSuspected,
    /// "Can't be equipped" (rules 301.5c, 701.3a): no Equipment can be
    /// attached to it, though an equip ability can still target it, and one
    /// attached to it becomes unattached (704.5n).
    CantBeEquipped,
    /// "Can't transform" (rules 701.27a, 101.2: the "can't" wins over any
    /// instruction or rule that would transform it, which then does nothing
    /// to it).
    CantTransform,
    /// "Can block [attackers] as though it had reach" (rules 702.17b,
    /// 509.1b): an exception to flying's blocking restriction (702.9b) for
    /// the attackers matching the filter only.
    BlockAsThoughReach(ObjectFilter),
    /// "Can block creatures with [evasion ability] as though they didn't
    /// have [it]" (rule 509.1b): an exception to that evasion ability's
    /// blocking restriction for this blocker (shadow, 702.28b; landwalk,
    /// 702.14c, every kind of it).
    BlockAsThoughAttackersLacked(Evasion),
}

/// An evasion ability a blocker may ignore
/// (`Restriction::BlockAsThoughAttackersLacked`).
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
pub enum Evasion {
    /// Shadow (rule 702.28b): only the attacker's shadow is ignored; a
    /// blocker with shadow still can't block a creature without it.
    Shadow,
    /// Every landwalk ability (rule 702.14c).
    Landwalk,
    /// One kind of landwalk (rules 702.14a, 702.14c): "as though they
    /// didn't have plainswalk" is `LandwalkOf(Keyword::Plainswalk)`.
    /// Another landwalk of the attacker still counts.
    LandwalkOf(Keyword),
}

impl Restriction {
    /// "Attacks this turn if able" (rule 508.1d).
    pub fn attacks_this_turn_if_able() -> Restriction {
        Restriction::AttacksThisTurnIfAble {
            whom: None,
            since: None,
        }
    }
    /// "Attacks [you] this turn if able" (rule 508.1d), `who` relative to
    /// the effect's controller.
    pub fn attacks_player_this_turn_if_able(who: Who) -> Restriction {
        Restriction::AttacksThisTurnIfAble {
            whom: Some(who),
            since: None,
        }
    }
    /// "Its activated abilities can't be activated" (rules 602.5, 101.2),
    /// mana abilities included.
    pub fn abilities_cant_be_activated() -> Restriction {
        Restriction::AbilitiesCantBeActivated {
            tap_cost_only: false,
            activators: Who::Any,
            abilities: WhichAbilities::Included,
        }
    }
    /// "Can block an additional N creatures each combat" (rule 509.1a), N
    /// fixed.
    pub fn block_additional(n: u32) -> Restriction {
        Restriction::BlockAdditional(Amount::Fixed(n as i32))
    }
    /// "Must be blocked if able" (rule 509.1c), by any creature.
    pub fn must_be_blocked_if_able() -> Restriction {
        Restriction::MustBeBlockedByIfAble(ObjectFilter::creature())
    }
    /// "Can't attack [you]" (rule 508.1c); planeswalkers may be attacked.
    pub fn cant_attack_player(who: Who) -> Restriction {
        Restriction::CantAttackPlayer {
            who,
            or_planeswalkers: false,
        }
    }
    /// "Can't attack [you] or planeswalkers [you] control" (rule 508.1c).
    pub fn cant_attack_player_or_planeswalkers(who: Who) -> Restriction {
        Restriction::CantAttackPlayer {
            who,
            or_planeswalkers: true,
        }
    }
    /// "Can't attack unless defending player controls [filter]" (rule
    /// 508.1c): it can't attack a player, or a planeswalker of a player,
    /// who controls no such permanent.
    pub fn cant_attack_unless_defending_player_controls(filter: ObjectFilter) -> Restriction {
        Restriction::CantAttackUnlessDefendingPlayer(Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: crate::effect::Objects::Matching(filter.you_control()),
                what: crate::effect::Aggregate::Count,
            },
            n: 1,
        })
    }
    /// "Can't attack alone" (rules 506.5, 508.1c).
    pub fn cant_attack_alone() -> Restriction {
        Restriction::CantAttackUnlessOthersAttack {
            at_least: 1,
            others: ObjectFilter::creature(),
        }
    }
    /// "Can't block alone" (rules 506.5, 509.1b).
    pub fn cant_block_alone() -> Restriction {
        Restriction::CantBlockUnlessOthersBlock {
            at_least: 1,
            others: ObjectFilter::creature(),
        }
    }
    /// "Creatures with [plainswalk] can be blocked as though they didn't
    /// have [plainswalk]" (rules 609.4, 702.14c), on every creature that
    /// could block.
    pub fn can_be_blocked_as_though_without(landwalk: Keyword) -> StaticAbility {
        StaticAbility::Restriction {
            filter: ObjectFilter::creature(),
            restriction: Restriction::BlockAsThoughAttackersLacked(Evasion::LandwalkOf(landwalk)),
        }
    }
    /// "Can block only creatures with [quality]" (rule 509.1b): can't block
    /// any creature that doesn't match.
    pub fn can_block_only(attackers: ObjectFilter) -> Restriction {
        Restriction::CantBlockCreatures(ObjectFilter::creature().except(attackers))
    }
}

/// Something about to happen, as the abilities that would stop or change it
/// name it: one a `StaticAbility::Cant` forbids (rules 101.2, 614.17), or
/// one a `StaticAbility::Replace` modifies (614.1).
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
pub enum ProposedEvent {
    /// "If [filter] would be put into a graveyard from anywhere".
    PutIntoGraveyard { what: ObjectFilter },
    /// "If [who] would mill one or more cards" (rule 701.17a).
    Mill { who: Who },
    /// "If [filter] would leave the battlefield" (rule 614.1a), for "exile
    /// it instead of putting it anywhere else".
    LeavesBattlefield { what: ObjectFilter },
    /// "If [who] would search a library" (rule 701.23f).
    SearchLibrary {
        who: Who,
        /// Only their own library, for a spell or ability they control:
        /// "[spells and abilities] can't cause their controller to search
        /// their library".
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        own_effect: bool,
    },
    /// "If [a spell or ability an opponent controls causes you to] discard
    /// [filter]".
    Discarded {
        what: ObjectFilter,
        by_opponent: bool,
    },
    /// "If an effect would create one or more [filter] tokens under [a
    /// player's] control" (the filter is matched against the tokens'
    /// characteristics as the effect would create them, rule 111.4). "If
    /// you would create one or more tokens": any player's control, of
    /// tokens you own, as the player creating a token is its owner (111.2).
    TokensCreated {
        by: Who,
        #[serde(default)]
        what: Option<ObjectFilter>,
    },
    /// "If one or more [kind] counters would be put on [filter]" (any kind
    /// when `counter` is `None`), whatever puts them.
    CountersPut {
        on: ObjectFilter,
        #[serde(default)]
        counter: Option<CounterKind>,
        /// Whose putting them it applies to (rule 122.6: a player puts
        /// counters; 122.6a: counters an object enters with are put by its
        /// controller unless the effect says otherwise): "if you would put
        /// one or more counters" is `You`, "if one or more counters would
        /// be put" `Any`.
        #[serde(default = "Who::any", skip_serializing_if = "Who::is_any")]
        by: Who,
        /// "... on a permanent or player" (rules 122.1 / 122.6: counters
        /// put on a player, such as poison counters, 122.1f): it also
        /// applies to counters put on these players; `None`: on permanents
        /// only.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on_players: Option<Who>,
        /// "If an effect would put" them (rule 614.16): not those put on to
        /// pay a cost (118.1, 606.4), by a turn-based action (a Saga's lore
        /// counter, 715.3c) or as a result of combat damage (120.3d).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        by_effect: bool,
    },
    /// "[Kind] counters [would be] removed from [filter]" (rule 122.1; any
    /// kind when `counter` is `None`), by a cost, an effect or the rules. It
    /// can be forbidden (`StaticAbility::cant_lose_counters`), not yet
    /// replaced.
    CountersRemoved {
        from: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        counter: Option<CounterKind>,
    },
    /// "If [a player] would gain life" (rules 614.1a, 119.3). Written with
    /// `ProposedEvent::life_gained(who)`.
    LifeGained {
        who: Who,
        /// "If a spell or ability would cause its controller to gain life"
        /// (rule 119.3): only life gained as an effect of a spell or ability
        /// controlled by the player who would gain it — not from lifelink
        /// damage, whose source causes the gain (120.3f, 702.15b).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        own_spell_or_ability: bool,
    },
    /// "If [a player] would lose life" (rules 614.1a, 119.3): life lost to
    /// an effect, from damage (120.3a: the damage itself is unchanged) or
    /// paid (119.4: paying life is losing it).
    LifeLost {
        who: Who,
        /// Only the life damage causes a player to lose (120.3a): "damage
        /// doesn't cause you to lose life". The damage is still dealt, and
        /// life is still lost and paid otherwise.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        from_damage: bool,
    },
    /// "If [a player] would lose life from radiation" (rules 729.1a,
    /// 614.1a): the inherent ability of their rad counters; replaced by an
    /// `Instead::Effect`, "that many" being the life.
    LifeLostFromRadiation { who: Who },
    /// "If [a player's] life total would be reduced to 0 or less" (rules
    /// 614.1a, 119.3, 119.4, 120.3a): life lost to an effect, from damage
    /// or paid that would leave that player's life total at 0 or less,
    /// after the effects modifying how much; replaced by an
    /// `Instead::Effect`, none of it is lost (the damage itself is still
    /// dealt). The effect happens for the replacement's controller, "that
    /// player" being the player and "that many" the life.
    LifeReducedToZeroOrLess { who: Who },
    /// "If [a player] would pay life [while condition]" (rules 119.4,
    /// 614.1a): the whole payment is the event; replaced by an
    /// `Instead::Effect`, no life is paid (or lost). Whether the life can be
    /// paid is still judged by the life total (119.4). `condition` is judged
    /// for the replacement's controller with `Amount::EventAmount` the life
    /// to be paid ("while your library has at least that many cards in
    /// it"); unmet, the payment happens as usual.
    LifePaid {
        who: Who,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        condition: Option<crate::effect::Condition>,
    },
    /// "If [who] would lose the game" (rules 614.1a, 104.3): every way a
    /// player loses (0 or less life, a draw from an empty library, ten
    /// poison counters, 704.5a-c; an effect saying they lose, 104.3e), but
    /// not an opponent's "you win the game" (104.2b) nor a concession
    /// (104.3a); replaced by an `Instead::Effect`, the player stays in the
    /// game and the effect happens for the replacement's controller.
    LoseGame { who: Who },
    /// "[Who] can't become the monarch" (rule 726.1).
    BecomesMonarch { who: Who },
    /// "[Who] can't win the game": an effect stating that they win (rule
    /// 104.2b).
    WinGame { who: Who },
    /// "If [filter] is tapped for [N or more] mana" (rule 106.12b: "tapped
    /// for mana of a specific ... amount"): modifies the mana that ability
    /// produces. Written with `ProposedEvent::tapped_for_mana(..)` and
    /// `.producing_at_least(n)`.
    TappedForMana {
        what: ObjectFilter,
        /// It applies only when the ability would produce at least this
        /// much mana (0: any).
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        at_least: u32,
        /// "... instead of any other color": only the colored mana it would
        /// produce is replaced, colorless mana staying as it is.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        colored_only: bool,
    },
    /// "If a spell or ability [a player controls] would add colored mana"
    /// (rules 106.3, 614.1a): each colored mana it would add, colorless mana
    /// staying as it is; with `Instead::ProducesType` ("that much white
    /// mana").
    ColoredManaAdded { by: Who },
    /// "If [a player] would draw [N] or more cards" (rule 121.2a: applied to
    /// the whole instruction, before any single draw).
    DrawsSeveral { who: Who, at_least: u32 },
    /// "If [filter source] would deal [combat / noncombat] damage [to an
    /// opponent or a permanent an opponent controls]" (rules 120.2a-b:
    /// combat damage and damage dealt as an effect of a spell or ability).
    DamageDealt {
        source: ObjectFilter,
        opponents_only: bool,
        #[serde(default)]
        combat: Option<bool>,
        /// "If damage would be dealt to [filter permanent]" (rule 614.1a):
        /// only damage dealt to a permanent matching it (or, with
        /// `to_player`, to a matching player).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<ObjectFilter>,
        /// "... to [a player / an opponent]" (rules 614.1a, 120.3): damage
        /// dealt to a player matching it. With `to` and `to_player` both
        /// `None` the damage may be dealt to anything; with either set, it
        /// must be dealt to what one of them names ("to a creature, battle,
        /// or opponent").
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to_player: Option<Who>,
    },
    /// "If [a player] would draw a card [while condition]" (rules 121.6,
    /// 614.11), the condition evaluated for the ability's controller
    /// ("while your library has no cards in it").
    Draw {
        who: Who,
        condition: Option<Condition>,
        /// Only a draw after this many this turn: "can't draw more than one
        /// card each turn" (121.2b).
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        already_drawn: u32,
    },
    /// "If [who] would learn" (rules 701.48a, 614.1a), with
    /// `Instead::Effect` or `Instead::Optional(Instead::Effect)` ("you may
    /// instead return this card to the battlefield"): the learning
    /// doesn't happen, the effect does.
    Learn { who: Who },
    /// "If [filter] would connive" (rule 701.50).
    Connive { what: ObjectFilter },
    /// "If [filter] would explore" (rules 701.44a, 614.1a), with
    /// `Instead::EffectThenEvent`: "instead you [effect], then that
    /// creature explores".
    Explore { what: ObjectFilter },
    /// "If [who] would proliferate" (rules 701.34a, 614.1a), with
    /// `Instead::Double`: "proliferate twice instead" (each a whole
    /// proliferate, with its own choice and event).
    Proliferate { who: Who },
    /// "If [who] would copy a spell one or more times" (rules 614.1a,
    /// 707.10), with `Instead::Plus`: "instead copy it that many times plus
    /// an additional time. You may choose new targets for the additional
    /// copy" (even when nothing lets that player choose new targets for the
    /// others). An instruction to copy several spells copies each of them.
    /// Not for copying a card or an ability.
    SpellCopied { by: Who },
    /// "If [who] would scry a number of cards" (rule 701.22a; scry 0 is no
    /// event, 701.22b), for "scry that many cards plus one instead" or, with
    /// `Instead::Effect`, "draw that many cards instead" (that many is
    /// `Amount::EventAmount`, however many cards the library has); it isn't
    /// a scry then, so nothing that triggers on one does.
    Scry { who: Who },
    /// "If [who] would face a villainous choice" (rules 701.55c, 614.1a),
    /// with `Instead::Plus`: "they face that choice an additional time".
    VillainousChoice { who: Who },
    /// "If [a player] would lose unspent mana" (rule 106.4: as steps and
    /// phases end).
    LoseUnspentMana { who: Who },
    /// "If [filter] would enter [the battlefield]" (rules 614.1a, 614.12),
    /// with `Instead::Exile`: "exile it instead". Which permanents it
    /// applies to is judged as each would exist on the battlefield (614.12:
    /// under the control it would enter with, face down if it would enter
    /// face down, a token if it's a copy of a permanent spell, 111.13);
    /// `Predicate::WasCast` tells a resolving permanent spell from a card
    /// put onto the battlefield ("and it wasn't cast"). Created tokens are
    /// entering too (111.1).
    Enters { what: ObjectFilter },
    /// "If [filter] would be destroyed" (rules 614.1a, 701.8), with
    /// `Instead::Effect`: "if enchanted land would be destroyed, instead
    /// sacrifice this Aura and that land gains indestructible until end of
    /// turn". Destruction by an effect or by the lethal damage and deathtouch
    /// state-based actions alike (701.8b); the permanent is the effect's
    /// `Objects::Triggering`.
    Destroyed { what: ObjectFilter },
    /// "If [filter] would untap during its controller's untap step" (rules
    /// 502.3, 614.1a), with `Instead::Effect`: "remove all wind counters from
    /// it instead". Only what that player would untap then: not a permanent
    /// that doesn't untap or that they choose not to untap, nor one another
    /// effect untaps, during that step or any other. The permanent is the
    /// effect's `Objects::Triggering`.
    UntapsInUntapStep { what: ObjectFilter },
    /// "If a spell or ability [`by`] control[s] would counter [a `what`
    /// spell]" (rules 614.1a, 701.6a), with `Instead::Effect`: the spell isn't
    /// countered (it stays where the effect puts it, and nothing sees it
    /// countered); the effect happens for the replacement's controller as part
    /// of the countering spell or ability's resolution (it may ask choices:
    /// "you may play that card"), the spell being `Objects::Triggering`, and
    /// that resolution then goes on. A spell that can't be countered isn't, so
    /// this doesn't apply to it (101.2).
    SpellCountered {
        by: Who,
        what: ObjectFilter,
        /// Only by a spell matching this ("can't be countered by blue or
        /// black spells").
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by_spell: Option<ObjectFilter>,
    },
    /// "Abilities can't be countered" (rule 701.6a).
    AbilityCountered,
}

impl ProposedEvent {
    /// "If [who] would gain life" (rules 614.1a, 119.3).
    pub fn life_gained(who: Who) -> Self {
        ProposedEvent::LifeGained {
            who,
            own_spell_or_ability: false,
        }
    }
    /// "If [who] would lose life" (rules 614.1a, 119.3), whatever the cause.
    pub fn life_lost(who: Who) -> Self {
        ProposedEvent::LifeLost {
            who,
            from_damage: false,
        }
    }
    /// "If a spell or ability would cause its controller to gain life"
    /// (rule 119.3), on `LifeGained`.
    pub fn caused_by_own_spell_or_ability(self) -> Self {
        match self {
            ProposedEvent::LifeGained { who, .. } => ProposedEvent::LifeGained {
                who,
                own_spell_or_ability: true,
            },
            other => panic!("caused_by_own_spell_or_ability on {other:?}"),
        }
    }
    /// "If [filter] is tapped for mana" (rule 106.12b).
    pub fn tapped_for_mana(what: ObjectFilter) -> Self {
        ProposedEvent::TappedForMana {
            what,
            at_least: 0,
            colored_only: false,
        }
    }
    /// "... for N or more mana" (rule 106.12b), on `TappedForMana`.
    pub fn producing_at_least(self, n: u32) -> Self {
        match self {
            ProposedEvent::TappedForMana {
                what, colored_only, ..
            } => ProposedEvent::TappedForMana {
                what,
                at_least: n,
                colored_only,
            },
            other => panic!("producing_at_least on {other:?}"),
        }
    }
    /// "... mana of [a color] instead of any other color" (rule 106.12b), on
    /// `TappedForMana`: colorless mana isn't replaced.
    pub fn colored_mana_only(self) -> Self {
        match self {
            ProposedEvent::TappedForMana { what, at_least, .. } => ProposedEvent::TappedForMana {
                what,
                at_least,
                colored_only: true,
            },
            other => panic!("colored_mana_only on {other:?}"),
        }
    }
    /// "If [source] would deal damage [to (permanents matching `to`) or
    /// (players matching `to_player`)]" (rule 614.1a; to anything when both
    /// are `None`): "if a noncreature source you control would deal damage
    /// to a creature, battle, or opponent".
    pub fn damage_dealt(
        source: ObjectFilter,
        to: Option<ObjectFilter>,
        to_player: Option<Who>,
    ) -> Self {
        ProposedEvent::DamageDealt {
            source,
            opponents_only: false,
            combat: None,
            to,
            to_player,
        }
    }

    /// "All [combat] damage that would be dealt to [a player] [by `from`
    /// sources]" ("all damage that would be dealt to you by unblocked
    /// creatures"); `None`: by anything, and of either kind.
    pub fn damage_to_player(who: Who, from: Option<ObjectFilter>, combat: Option<bool>) -> Self {
        ProposedEvent::DamageDealt {
            source: from.unwrap_or_else(|| ObjectFilter::in_zone(crate::target::FilterZone::Any)),
            opponents_only: false,
            combat,
            to: None,
            to_player: Some(who),
        }
    }

    /// "If [by] would put one or more [counter] counters on [on]" (rules
    /// 614.1a, 122.6; any kind when `counter` is `None`).
    pub fn counters_put(on: ObjectFilter, counter: Option<CounterKind>, by: Who) -> Self {
        ProposedEvent::CountersPut {
            on,
            counter,
            by,
            on_players: None,
            by_effect: false,
        }
    }

    /// "If an effect would put one or more [counter] counters on [on]" (rule
    /// 614.16): a `CountersPut` of an effect's counters only. Other events
    /// are unchanged.
    pub fn by_an_effect(mut self) -> Self {
        if let ProposedEvent::CountersPut { by_effect, .. } = &mut self {
            *by_effect = true;
        }
        self
    }

    /// "If [by] would put one or more [counter] counters on [on]" with `on`
    /// a player and no permanent ("if you would get one or more poison
    /// counters", rules 614.1a, 122.6).
    pub fn counters_put_on_players(counter: Option<CounterKind>, by: Who, on: Who) -> Self {
        ProposedEvent::CountersPut {
            // No object: an empty "any of".
            on: ObjectFilter::permanent().with(crate::target::Predicate::AnyOf(vec![])),
            counter,
            by,
            on_players: Some(on),
            by_effect: false,
        }
    }

    /// "... on a permanent or player": a `CountersPut` that also applies
    /// to counters put on these players (rule 122.6). Other events are
    /// unchanged.
    pub fn or_players(mut self, who: Who) -> Self {
        if let ProposedEvent::CountersPut { on_players, .. } = &mut self {
            *on_players = Some(who);
        }
        self
    }
}

/// What happens instead (rule 614.1a).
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
pub enum Instead {
    /// "It enters under your control instead" (of `ProposedEvent::Enters`),
    /// "it's created under your control instead" (of
    /// `ProposedEvent::TokensCreated`); rule 616.1b: applied before the
    /// other effects that would modify the event. A token is still owned by
    /// the player creating it (111.2).
    EntersUnderYourControl,
    Exile,
    ShuffleIntoLibrary,
    /// "Put it on top of its owner's library instead" (rule 614.1a), for
    /// `ProposedEvent::PutIntoGraveyard` ("if this creature would die").
    PutOnTopOfLibrary,
    /// "Put it on the bottom of its owner's library instead" (rule 614.1a),
    /// for `ProposedEvent::PutIntoGraveyard` ("if that spell would be
    /// put into a graveyard").
    PutOnBottomOfLibrary,
    /// "Return it to its owner's hand instead" (rule 614.1a), for
    /// `ProposedEvent::PutIntoGraveyard` ("if a creature you control
    /// would die"): judged by the object where it is (a creature dying is
    /// one on the battlefield).
    ReturnToHand,
    PutOntoBattlefield,
    /// Twice that many / that much.
    Double,
    /// "Half that many [counters] instead, rounded down / up" (rules
    /// 614.1a, 107.1a), for `ProposedEvent::CountersPut` (each kind of
    /// counter halved on its own); "it deals half that damage, rounded
    /// down, instead", for `ProposedEvent::DamageDealt` (not prevention:
    /// unpreventable damage is halved too, and 0 damage isn't dealt).
    Half {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        round_up: bool,
    },
    /// "Triple that damage" (rule 614.1a), for
    /// `ProposedEvent::DamageDealt`; "three times that many of those
    /// tokens are created instead", for `ProposedEvent::TokensCreated`;
    /// "three times as much of that mana" (rule 106.12b), for
    /// `ProposedEvent::TappedForMana`.
    Triple,
    /// "It produces [`to`] mana instead of [`from`] mana" (rules 106.12b,
    /// 614.1a), for `ProposedEvent::TappedForMana`: only that type among the
    /// mana, as much of it.
    ProducesInsteadOf {
        from: ManaType,
        to: ManaType,
    },
    /// "It produces [this mana] instead of any other type and amount"
    /// (rules 106.12b, 614.1a), for `ProposedEvent::TappedForMana`.
    Produces(Vec<ManaType>),
    /// "It produces [type] mana instead of any other type [and amount]"
    /// (rules 106.12b, 614.1a), for `ProposedEvent::TappedForMana` and
    /// `ProposedEvent::ColoredManaAdded`: as much mana as it would have produced (`amount`: that much, when the
    /// text replaces the amount too), all of one type among `options`. With
    /// several ("mana of a color of your choice"), the player tapping it
    /// for mana names the type as they activate the ability (605.3b,
    /// `ManaSource::mana_choice`), whatever that ability offers itself.
    ProducesType {
        options: Vec<ManaType>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        amount: Option<u32>,
    },
    /// "That many [token] are created instead" (rule 614.1a, for
    /// `ProposedEvent::TokensCreated`): the tokens the effect would
    /// create are replaced by as many of these.
    CreateTokens(Box<crate::card::CardDefinition>),
    /// "Those tokens plus [a token] are created instead" (rule 614.1a, for
    /// `ProposedEvent::TokensCreated`): one of these is created along
    /// with them, in the same event (111.1); 614.5: this effect doesn't
    /// apply again to it, others do.
    AlsoCreateToken(Box<crate::card::CardDefinition>),
    /// "Those tokens plus that many [token] are created instead" (rule
    /// 614.1a, for `ProposedEvent::TokensCreated`): `AlsoCreateToken` with
    /// as many of these as there are tokens the replacement applies to.
    AlsoCreateThatMany(Box<crate::card::CardDefinition>),
    /// "Instead create one of each" (rule 614.1a, for
    /// `ProposedEvent::TokensCreated`): each token the replacement applies
    /// to ("if you would create a Clue, Food, or Treasure token") becomes
    /// one of each of these, in the same event (111.1).
    CreateOneOfEach(Vec<crate::card::CardDefinition>),
    /// "That many tokens that are copies of [the object `Objects` denotes]
    /// are created instead" (rules 614.1a, 707.2, 111.5, for
    /// `ProposedEvent::TokensCreated`): the object is evaluated for the
    /// replacement's controller with its source as "this" ("equipped
    /// creature", "enchanted permanent"); with no such object it doesn't
    /// apply.
    CreateTokenCopies(crate::effect::Objects),
    /// "[You may] instead choose [an object matching the filter] and create
    /// that many tokens that are copies of [it]" (rules 614.1a, 707.2, for
    /// `ProposedEvent::TokensCreated`, inside `Optional`): the replacement's
    /// controller chooses as they apply it (a choice, not a target; asked
    /// as `EffectChoice::ChooseObjects`); with nothing to choose it doesn't
    /// apply.
    CreateCopiesOfChosen(ObjectFilter),
    /// "You may [instead ...]" (rule 614.1a: the effect's own words make
    /// applying it optional): the replacement's controller chooses whether
    /// to apply the inner replacement as the event would happen
    /// (`EffectChoice::ApplyReplacement`). Honoured for
    /// `ProposedEvent::TokensCreated`, for `ProposedEvent::Draw` with
    /// an `Effect` inside (declined, this effect leaves the draw alone,
    /// 614.5), and for `ProposedEvent::PutIntoGraveyard` with one of the destinations
    /// that event takes inside: the affected object's controller is asked
    /// before the event, wherever it happens
    /// (`Decision::OptionalReplacement`, rule 616.1). For
    /// `ProposedEvent::DamageDealt` with one of the redirections inside, the
    /// replacement's controller is asked for each source's damage to each
    /// recipient (`Decision::OptionalRedirection`).
    Optional(Box<Instead>),
    /// "[Instead]. [Effect]" (rule 614.1a), for
    /// `ProposedEvent::PutIntoGraveyard`: what follows the object going
    /// elsewhere, the card it became being the effect's
    /// `Objects::Triggering`.
    Then(Box<Instead>, Box<Effect>),
    /// "Instead that card is revealed and [the inner replacement]" (rules
    /// 614.1a, 701.20a): the card is revealed to every player as the
    /// replacement applies, then the inner one applies. Honoured for
    /// `ProposedEvent::PutIntoGraveyard`.
    Reveal(Box<Instead>),
    /// "[Instead A] or [instead B]" (rules 614.1a, 616.1: one replacement
    /// effect offering a choice of how to replace the event): inside
    /// `Optional`, the replacement's controller chooses one of these or
    /// none in one choice (`EffectChoice::ApplyReplacement` with `options`)
    /// ("you may instead create that many [A] or that many [B]").
    /// Honoured for `ProposedEvent::TokensCreated`.
    OneOf(Vec<Instead>),
    /// "The next time [event] would happen [this turn], [instead]" (rules
    /// 614.1a, 611.2a: the effect lasts until it has applied once): on an
    /// ability a player has until end of turn (`Effect::GrantPlayerAbilities`),
    /// the inner replacement, after which those abilities end. Honoured for
    /// `ProposedEvent::Draw`, `Destroyed`, `Enters` and `LoseGame`.
    NextTimeOnly(Box<Instead>),
    /// "That much plus N" / "that many plus N" (rule 614.1a), N computed
    /// for the replacement's controller with its source as "this" as it
    /// applies (608.2h: "plus X, where X is this creature's power"). (A
    /// plain number, as states saved before it was an `Amount` have it,
    /// still reads as `Fixed`.)
    Plus(#[serde(deserialize_with = "crate::effect::amount_or_number")] Amount),
    /// "[That source] deals damage equal to N instead" when it would deal
    /// less than N (rule 614.1a), for `ProposedEvent::DamageDealt`: N
    /// computed for the replacement's controller with its source as "this"
    /// as the damage would be dealt (the comparison is made then, once);
    /// damage of N or more is left alone.
    RaiseTo(Amount),
    /// "[That source] deals N damage instead" when it would deal more than N
    /// (rule 614.1a: not prevention), for `ProposedEvent::DamageDealt`: N
    /// computed as for `RaiseTo`; damage of N or less is left alone.
    LowerTo(Amount),
    /// "[That source] deals N damage instead" whatever it would deal (rule
    /// 614.1a: not prevention; 614.5: once for each damage event, so other
    /// effects may change it afterwards), for
    /// `ProposedEvent::DamageDealt`: N computed as for `RaiseTo`.
    SetTo(Amount),
    /// "Is dealt to [the permanent matching the filter] instead" (rule
    /// 614.9: a redirection effect).
    RedirectTo(ObjectFilter),
    /// "It deals that damage to its controller instead" (rule 614.9): is
    /// dealt to the controller of the damage's source (as it is, or last
    /// existed), for the events `RedirectTo` takes.
    RedirectToSourcesController,
    /// "That damage is dealt to you instead" (rule 614.9), the replacement
    /// effect's controller, for the events `RedirectTo` takes.
    RedirectToYou,
    /// "Is dealt to its controller instead" (rule 614.9), of damage that
    /// would be dealt to a permanent: to that permanent's controller.
    RedirectToItsController,
    /// "Damage that would reduce your life total to less than N reduces it
    /// to N instead" (rules 614.1a, 120.3a), for
    /// `ProposedEvent::damage_to_player`: the damage is dealt in full (its
    /// source's lifelink and "deals damage" triggers see all of it), but the
    /// player loses life only down to N.
    ReducesLifeTotalTo(i32),
    /// "If damage dealt to [a planeswalker] would result in all loyalty
    /// counters on it being removed, instead all but N of those counters are
    /// removed" (rules 614.1a, 120.3c), for `ProposedEvent::DamageDealt`
    /// to a permanent: the damage is dealt in full (lifelink, "deals
    /// damage" triggers, excess damage), but it leaves N loyalty counters
    /// (or as many as it had, if fewer).
    RemovesAllButCounters(u32),
    /// "[Effect] instead": the event doesn't happen and this effect does,
    /// for the ability's controller with its source as "this".
    Effect(Box<Effect>),
    /// "Regenerate it" as a static ability's replacement (rule 701.19b),
    /// for `ProposedEvent::Destroyed` ("if this creature would be
    /// destroyed, regenerate it"): each time the permanent would be
    /// destroyed, instead all damage is removed from it, its controller
    /// taps it and it's removed from combat; no shield is used up. Rule
    /// 701.19c: not if it can't be regenerated.
    Regenerate,
    /// "You win the game instead" (rule 104.2b): the ability's controller.
    WinTheGame,
    /// "Instead [effect], then [the event]" (rule 614.1a: the event is
    /// replaced by the effect followed by the event itself, which this
    /// effect doesn't modify again, 614.5): "if a creature you control would
    /// connive, instead you draw a card, then that creature connives". The
    /// effect is followed for the ability's controller with its source as
    /// "this".
    EffectThenEvent(Box<Effect>),
    /// "Instead [the event], then [effect]" (rule 614.1a), for
    /// `ProposedEvent::Enters`: the permanent enters, then the effect follows
    /// for the replacement's controller as part of the same event, before
    /// anything else. Judged before it enters (614.12), with what enters at
    /// the same time not there yet either. `PlayerRef::ThatPlayer` is
    /// who put it onto the battlefield, `Objects::Triggering` the permanent.
    EventThenEffect(Box<Effect>),
    /// "That mana becomes [type] instead" (rule 614.1a, for
    /// `ProposedEvent::LoseUnspentMana`): the mana isn't lost; it stays in
    /// the pool as mana of this type.
    BecomeMana(ManaType),
    /// "Discard it, but you may put it on top of your library instead of
    /// into your graveyard" (for a discard an effect causes): the player
    /// chooses which of the discarded cards go on top (701.9c: they're then
    /// in a hidden zone without being revealed). With `reveal`, "you may
    /// reveal that card and put it on top of your library instead" (rule
    /// 701.20a): each is revealed first, so every player knows it there
    /// (logged, and remembered as known while it stays on top unshuffled).
    MayPutOnTopOfLibrary {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        reveal: bool,
    },
    /// "Searches the top N cards of that library instead" (rule 701.23f:
    /// the search still counts as searching the library, so instructions
    /// referring to it, such as shuffling, still apply).
    SearchTopCards(u32),
    /// "Instead exile it [and then]", "with" this ability's source (rules
    /// 607.2b / 614.14: linked to the source's ability referring to cards
    /// exiled with it, which sees only cards this replacement exiled):
    /// from the zone the event's filter names ("if a creature an opponent
    /// controls would die", a permanent; "if a card ... would be put into
    /// an opponent's graveyard from anywhere", `FilterZone::Any`, rule
    /// 614.1a); `then` follows for the source's controller.
    ExileWithSource(Option<Box<Effect>>),
    /// "Exile that card with [N kind] counters on it instead" (rules
    /// 614.1a, 122.6), for `ProposedEvent::PutIntoGraveyard`.
    ExileWithCounters(Vec<(crate::object::CounterKind, u32)>),
    /// "[They] enter as copies of [the chosen creature]" (rules 614.1c,
    /// 707.5), for `ProposedEvent::Enters`, given by a resolving effect
    /// (`Effect::GrantPlayerAbilities`, usually under `NextTimeOnly`): the
    /// filter names the object (bound to it as the effect resolves, "the
    /// chosen creature"), copied as it is or as it last existed on the
    /// battlefield (707.2).
    EnterAsCopyOf(ObjectFilter),
    /// "Instead [it gets / you get] N [counters], and [effect]" (rule
    /// 614.1a), for `ProposedEvent::CountersPut`: the number of counters
    /// becomes `count` (computed for the replacement's controller with its
    /// source as "this", as it applies), and `then` follows for that
    /// controller, "that player" being the player getting them ("instead
    /// you get one poison counter and you can't get additional poison
    /// counters this turn").
    Exactly {
        count: Amount,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        then: Option<Box<Effect>>,
    },
    /// "[It] enters with N additional [kind] counters on it" (rules 614.1c,
    /// 122.6a), for `ProposedEvent::Enters`, N computed for the
    /// replacement's controller as it applies. Inside `NextTimeOnly` ("the
    /// next time one or more enchantment creatures you control enter this
    /// turn, each enters with two additional +1/+1 counters"), it applies
    /// to every permanent entering in that one event, and the abilities
    /// granted with it end once they have entered (611.2a). (A permanent's
    /// own "enters with" is `StaticAbility::EntersWithCounters`.)
    EntersWithCounters {
        counter: CounterKind,
        count: Amount,
    },
}

impl Instead {
    /// "That much plus N" with a fixed N.
    pub fn plus(n: i32) -> Instead {
        Instead::Plus(Amount::Fixed(n))
    }
    /// This replacement with its amount computed for `controller` and
    /// `source` (rule 608.2h), as it's about to apply: `Plus` then holds a
    /// fixed number (`plus_n`).
    pub(crate) fn evaluated(
        self,
        s: &crate::state::GameState,
        controller: crate::ids::PlayerId,
        source: crate::ids::ObjectId,
    ) -> Instead {
        match self {
            Instead::Plus(a) => Instead::Plus(Amount::Fixed(s.evaluate_amount(
                &a,
                controller,
                Some(source),
            ))),
            Instead::Exactly { count, then } => Instead::Exactly {
                count: Amount::Fixed(s.evaluate_amount(&count, controller, Some(source))),
                then,
            },
            other => other,
        }
    }
    /// N of an evaluated "plus N" (0 for anything else).
    pub(crate) fn plus_n(&self) -> i32 {
        match self {
            Instead::Plus(Amount::Fixed(n)) => *n,
            _ => 0,
        }
    }
}

/// What an "as this enters, choose ..." ability asks for.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum EnterChoiceKind {
    CreatureType,
    Color,
    /// "As this enters, choose two colors" (rules 614.12a, 105.1): after
    /// `Color`, the second, a different one (`second_chosen_color`; "of the
    /// chosen colors": `SourceRelation::SecondChosenColor`). Answered as
    /// `Color` is.
    SecondColor,
    CardName,
    /// "As this enters, choose odd or even" (rule 607.2f: words with no
    /// rules meaning, linked to abilities referring to "the chosen
    /// quality"): answer `ChooseOption` 0 for even, 1 for odd.
    OddOrEven,
    /// "As this enters, choose left or right" (rule 614.12a: a direction
    /// around the table, linked to abilities referring to "the chosen
    /// direction"): answer `ChooseOption` 0 for left, 1 for right.
    Direction,
    /// "As this enters, pay any amount of life" (rule 607.2g: linked to the
    /// ability referring to "the life paid as this entered"): answer
    /// `ChooseOption` with the amount (at most your life total, 119.4).
    PayAnyLife,
    /// "... The amount you pay can't be more than [max]": as `PayAnyLife`,
    /// the most computed from the permanent's
    /// `StaticAbility::AsEntersPayLife`.
    PayLifeUpTo {
        max: u32,
    },
    /// "As this enters, it becomes your choice of ..." (rule 208.2b): answer
    /// `ChooseOption` with the index of one of the `options` of the
    /// permanent's `StaticAbility::AsEntersBecomes`.
    Becomes {
        options: u32,
    },
    /// "Choose a nonland card name" (rule 201.4a: a card name with certain
    /// characteristics must be the name of a card that has them).
    NonlandCardName,
    /// "Choose a land card name" (rule 201.4a).
    LandCardName,
    /// "Choose a creature card name" (rule 201.4a).
    CreatureCardName,
    /// "Choose an artifact card name" (rule 201.4a).
    ArtifactCardName,
    /// "Choose a nonbasic land card name" (rule 201.4a).
    NonbasicLandCardName,
    /// "Choose a card name other than a basic land card name" (rule
    /// 201.4a).
    NotBasicLandCardName,
    /// The second of "you and an opponent each choose a card name other than
    /// a basic land card name" (rules 614.12a, 201.4a): the object's
    /// `second_chosen_name`, one of "the chosen names"
    /// (`ObjectFilter::chosen_name`); with
    /// `Ability::as_enters_opponent_chooses`, the opponent's.
    SecondCardName,
    /// "Choose a nonartifact, nonland card name" (rule 201.4a).
    NonartifactNonlandCardName,
    /// "Choose a noncreature, nonland card name" (rule 201.4a).
    NoncreatureNonlandCardName,
    /// "As this enters, you may pay N life. If you don't, it enters tapped"
    /// (614.12): answer `ChooseOption` 1 to pay, 0 to decline.
    PayLifeOrEnterTapped(u32),
    /// "Choose a card type" (rule 205.2a): answer `ChooseName` with its
    /// name ("Artifact", "Enchantment", ...), one of the decision's
    /// `options`; it's the source's chosen card type
    /// (`ObjectFilter::chosen_card_type`).
    CardType,
    /// "Choose a basic land type" (rule 305.6: Plains, Island, Swamp,
    /// Mountain or Forest): answer `ChooseName`; it's the source's chosen
    /// type, as a chosen creature type is ("this land is the chosen type":
    /// `CharacteristicChanges::add_chosen_type`, `ObjectFilter::chosen_type`).
    BasicLandType,
    /// "Choose a land type" (rule 205.3i: any land type, basic or not):
    /// answer `ChooseName` with one of the decision's `options`; the
    /// source's chosen type.
    LandType,
    /// "Choose two basic land types": after `BasicLandType`, the second, a
    /// different one (`CharacteristicChanges::set_second_chosen_type`).
    SecondBasicLandType,
    /// "Choose a planeswalker type" (rule 205.3j): answer `ChooseName` with
    /// one of the decision's `options` ("Ajani", "Jace", ...); it's the
    /// source's chosen type, as a chosen creature type is
    /// (`ObjectFilter::chosen_type`).
    PlaneswalkerType,
    /// Rule 614.12c: "choose [anchor word A] or [anchor word B]": answer
    /// `ChooseOption` 0 for the first, 1 for the second (`chosen_anchor`).
    /// Likewise "choose two abilities from among [abilities]" (rule 607.2d):
    /// answer with the index of one of the combinations
    /// (`StaticAbility::AsEntersChoose::abilities`).
    AnchorWord,
    /// "As this enters, each player chooses [word A] or [word B]" (rules
    /// 614.12a, 607.2d): asked of each player in turn order, the active
    /// player first, each knowing what those before chose (101.4); answer
    /// as `AnchorWord` (`GameObject::words_chosen`; "players who chose
    /// [word]": `ControllerFilter::ChoseWord`).
    WordOfEachPlayer,
    /// "As this enters, you may behold a [quality]. If you don't, it enters
    /// tapped" (`StaticAbility::BeholdOrEntersTapped`, rule 701.4a): answer
    /// `ChooseOption` 1 to behold (you must control or hold a card of that
    /// quality; which one doesn't change the game), 0 to have it enter
    /// tapped.
    BeholdOrEnterTapped,
    /// "You may have this enter tapped. If you do, [effect]"
    /// (`StaticAbility::MayEnterTapped`): answer `ChooseOption` 1 to have it
    /// enter tapped, 0 not to.
    MayEnterTapped,
    /// Riot (rule 702.136a): answer `ChooseOption` 1 for the additional
    /// +1/+1 counter, 0 for haste.
    Riot,
    /// Tribute N (rule 702.104a), asked of the opponent: answer
    /// `ChooseOption` 1 to put N +1/+1 counters on it (paying tribute), 0
    /// not to.
    Tribute(u32),
    /// Unleash (rule 702.98a): answer `ChooseOption` 1 for the additional
    /// +1/+1 counter, 0 for none.
    Unleash,
    /// "Enters with your choice of [counters]" (rules 614.1c, 614.12;
    /// `StaticAbility::EntersWithCounterChoice`): answer `ChooseOption` with
    /// the index of a kind among those not chosen yet, in the order the
    /// ability lists them.
    Counter,
    /// "As this enters, choose a player" (rule 614.12a): asked with
    /// `Decision::ChoosePlayer`; the player is "the chosen player" of the
    /// permanent's linked abilities (607.2d; `PlayerRef::ChosenPlayer`,
    /// `ControllerFilter::ChosenPlayer`, `StaticAbility::ForChosenPlayer`).
    Player,
    /// "As this enters, choose an opponent": `Player`, among the
    /// controller's opponents (with one, there's nothing to choose).
    Opponent,
    /// "As this enters, secretly choose an opponent" (rules 614.12a, 607.2d):
    /// `Opponent`, but only the chooser sees who it is
    /// (`GameObject::player_chosen_secretly_by`) until
    /// `Cost::RevealChosenPlayer` reveals it (701.20a).
    SecretOpponent,
    /// "As this enters, choose a number between `min` and `max`" (rule
    /// 614.12a), or, with no `max`, any number from `min` up ("choose a
    /// number", rule 107.1: an integer): answer `ChooseOption` with the
    /// number; it's the source's last chosen number (607.2d;
    /// `Amount::ChosenNumber`).
    Number {
        min: u32,
        max: Option<u32>,
    },
    /// Rule 508.4: what a creature entering attacking
    /// (`StaticAbility::EntersTappedAndAttacking`) attacks, chosen by its
    /// controller as it enters: answer `ChooseOption` with an index into
    /// the defending player and the planeswalkers and battles it could
    /// attack, in the order the decision's labels list them.
    AttackTarget,
}

impl EnterChoiceKind {
    /// Rule 201.4: the choice is a card name (of any card, or of one with
    /// the stated characteristics, 201.4a).
    pub fn is_card_name(&self) -> bool {
        matches!(
            self,
            EnterChoiceKind::CardName
                | EnterChoiceKind::NonlandCardName
                | EnterChoiceKind::LandCardName
                | EnterChoiceKind::CreatureCardName
                | EnterChoiceKind::ArtifactCardName
                | EnterChoiceKind::NonbasicLandCardName
                | EnterChoiceKind::NotBasicLandCardName
                | EnterChoiceKind::SecondCardName
                | EnterChoiceKind::NonartifactNonlandCardName
                | EnterChoiceKind::NoncreatureNonlandCardName
        )
    }
}

impl Trigger {
    /// Rules 603.6c / 603.10a: a leaves-the-battlefield trigger condition,
    /// which looks back in time ("whenever a creature you control dies"),
    /// also as one alternative of "whenever [A] or [B]" (603.2c: "whenever
    /// this creature enters or another creature you control dies").
    pub fn is_leaves_the_battlefield(&self) -> bool {
        match self {
            Trigger::AnyOf(list) => list.iter().any(Trigger::is_leaves_the_battlefield),
            Trigger::On(f) | Trigger::OneOrMore(f) | Trigger::OneOrMoreOnEach(f) => {
                f.is_leaves_the_battlefield()
            }
            Trigger::During { trigger, .. } | Trigger::While { trigger, .. } => {
                trigger.is_leaves_the_battlefield()
            }
            _ => false,
        }
    }

    /// Rule 603.10a: a zone-change trigger condition that looks back in
    /// time ([`EventFilter::looks_back`]), also as one alternative of
    /// "whenever [A] or [B]" (603.2c).
    pub fn looks_back(&self) -> bool {
        match self {
            Trigger::AnyOf(list) => list.iter().any(Trigger::looks_back),
            Trigger::On(f) | Trigger::OneOrMore(f) | Trigger::OneOrMoreOnEach(f) => f.looks_back(),
            Trigger::During { trigger, .. } | Trigger::While { trigger, .. } => {
                trigger.looks_back()
            }
            _ => false,
        }
    }

    /// Rules 601.3 / 603.2: a trigger condition about a card played by its
    /// source's own permission (`Trigger::plays_with_its_permission`).
    pub(crate) fn is_own_permission_used(&self) -> bool {
        match self {
            Trigger::AnyOf(list) => list.iter().any(Trigger::is_own_permission_used),
            Trigger::On(f) | Trigger::OneOrMore(f) | Trigger::OneOrMoreOnEach(f) => {
                f.when.contains(&EventPredicate::PlayedBySourcesPermission)
            }
            Trigger::During { trigger, .. } | Trigger::While { trigger, .. } => {
                trigger.is_own_permission_used()
            }
            _ => false,
        }
    }

    /// Rule 603.10d: a trigger condition about losing control of a
    /// permanent, which looks back in time
    /// ([`EventFilter::is_losing_control`]).
    pub fn is_losing_control(&self) -> bool {
        match self {
            Trigger::AnyOf(list) => list.iter().any(Trigger::is_losing_control),
            Trigger::On(f) | Trigger::OneOrMore(f) | Trigger::OneOrMoreOnEach(f) => {
                f.is_losing_control()
            }
            Trigger::During { trigger, .. } | Trigger::While { trigger, .. } => {
                trigger.is_losing_control()
            }
            _ => false,
        }
    }

    /// "When this permanent enters".
    pub fn this_enters() -> Trigger {
        Trigger::enters(ObjectFilter::attached_self())
    }
    /// "When this creature dies".
    pub fn this_dies() -> Trigger {
        Trigger::dies(ObjectFilter::attached_self())
    }
    /// "When this permanent leaves the battlefield".
    pub fn this_leaves() -> Trigger {
        Trigger::leaves_battlefield(ObjectFilter::attached_self())
    }
    /// "When this card is put into [to] from [from]" ("when this card is
    /// put into your hand from your graveyard"). Rule 603.10a: a card
    /// leaving a graveyard looks back, so its abilities that work in the
    /// graveyard (`Ability::triggered_from_graveyard`) see it leave.
    pub fn this_card_moves(
        from: crate::target::FilterZone,
        to: crate::target::FilterZone,
    ) -> Trigger {
        Trigger::On(
            EventFilter::new(crate::event::EventKind::ZoneChange)
                .object(ObjectFilter::in_zone(crate::target::FilterZone::Any).this())
                .from(from)
                .to(to),
        )
    }
    /// "Whenever this creature attacks".
    pub fn this_attacks() -> Trigger {
        Trigger::attacks(ObjectFilter::attached_self())
    }
    /// "At the beginning of your upkeep".
    pub fn your_upkeep() -> Trigger {
        Trigger::step_begins(crate::turn::Step::Upkeep, Who::You)
    }
    /// "At the beginning of your end step" (rule 513.1a: older "at end of
    /// turn" wording means this).
    pub fn your_end_step() -> Trigger {
        Trigger::step_begins(crate::turn::Step::End, Who::You)
    }
    /// "When you cast this spell" (rule 113.6k: it triggers from the
    /// stack, for the spell itself).
    pub fn you_cast_this_spell() -> Trigger {
        Trigger::casts(Who::You, ObjectFilter::spell().this())
    }
    /// "Whenever you cast [filter] spell".
    pub fn you_cast(spell: ObjectFilter) -> Trigger {
        Trigger::casts(Who::You, spell)
    }
    /// "Whenever this creature deals combat damage to a player".
    pub fn this_deals_combat_damage_to_player() -> Trigger {
        Trigger::deals_damage(
            ObjectFilter::attached_self(),
            Some(true),
            DamageRecipient::Player(Who::Any),
        )
    }

    /// "Whenever [filter] enters" (rule 603.6a; 700.15: "enters" is short
    /// for "enters the battlefield"), e.g. "this permanent", "another
    /// creature you control" or landfall's "a land you control". The
    /// entering permanent is the extra object.
    pub fn enters(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::enters(what))
    }
    /// "Whenever [filter] dies" (rules 603.6c, 603.10a): the filter is
    /// checked against the creature as it last existed on the battlefield.
    /// The card in the graveyard is the extra object, its controller the
    /// extra player.
    pub fn dies(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::dies(what))
    }
    /// "When you sacrifice [filter]" (rule 701.21, looking back per 603.10a).
    pub fn sacrificed(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Sacrificed).object(what))
    }
    /// "When [filter] leaves the battlefield" (rules 603.6c, 603.10a): a
    /// leaves-the-battlefield ability looks back in time, so the filter is
    /// checked against the permanent as it last existed and the source's
    /// own ability triggers too. The object in its new zone is the extra
    /// object, its last controller the extra player.
    pub fn leaves_battlefield(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::leaves_battlefield(what))
    }
    /// "Whenever [filter] leaves the battlefield without dying" (rules
    /// 603.6c, 700.4): to any zone but a graveyard, looking back like
    /// `leaves_battlefield`. "Whenever one or more [filter] leave the
    /// battlefield without dying" is `Trigger::OneOrMore` of
    /// `EventFilter::leaves_battlefield_without_dying`.
    pub fn leaves_battlefield_without_dying(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::leaves_battlefield_without_dying(what))
    }
    /// "Whenever [filter] attacks" (rule 508.3a: once for each matching
    /// attacker, which is the extra object). With a "you control" filter,
    /// "whenever you attack with [a creature]" (508.3c).
    pub fn attacks(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Attacked).object(what))
    }
    /// "Whenever you attack [with N or more creatures]" (rule 508.3d).
    pub fn attack(who: Who, min_attackers: u32) -> Trigger {
        Trigger::On(
            EventFilter::attacked(who).with(EventPredicate::AmountAtLeast(min_attackers as i32)),
        )
    }
    /// "Whenever you attack with N or more [filter] creatures" (rules 508.1,
    /// 603.2): once for the declaration, counting only matching attackers.
    pub fn attack_with(who: Who, attackers: ObjectFilter, n: u32) -> Trigger {
        Trigger::On(
            EventFilter::attacked(who).with(EventPredicate::ObjectsAtLeast {
                filter: attackers,
                n,
            }),
        )
    }
    /// "Whenever [filter] attacks alone" (rule 506.5: it's the only
    /// creature declared as an attacker): the attacker is the extra object.
    pub fn attacks_alone(what: ObjectFilter) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::Attacked)
                .with(EventPredicate::AmountAtMost(1))
                .object(what),
        )
    }
    /// "At the beginning of [your / each player's] [step]" (rule 603.2b):
    /// the step's active player is the extra player.
    pub fn step_begins(step: crate::turn::Step, who: Who) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::StepBegan)
                .with(EventPredicate::Step(step))
                .by(who),
        )
    }
    /// "At the beginning of [player]'s [step]", the player named by a
    /// reference ("the chosen player's upkeep", "enchanted creature's
    /// controller's upkeep").
    pub fn step_begins_of(step: crate::turn::Step, player: crate::effect::PlayerRef) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::StepBegan)
                .with(EventPredicate::Step(step))
                .with(EventPredicate::PlayerIs(player)),
        )
    }
    /// "Whenever [you / an opponent / a player] cast(s) [filter] spell"
    /// (rule 601.2i): the spell is the extra object, the caster the extra
    /// player.
    pub fn casts(who: Who, spell: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::cast(who, spell))
    }
    /// "When you [play a card this object's own static ability lets you]"
    /// ("Once each turn, you may cast ... from the top of your library. When
    /// you do, ..."; rules 601.2i, 305.1): the spell cast or the land played
    /// is the extra object.
    pub fn plays_with_its_permission() -> Trigger {
        let used = |kind| {
            Trigger::On(EventFilter::new(kind).with(EventPredicate::PlayedBySourcesPermission))
        };
        Trigger::AnyOf(vec![
            used(EventKind::SpellCast),
            used(EventKind::LandPlayed),
        ])
    }
    /// "Whenever [who] copies a [filter] spell" (rule 707.10,
    /// `GameEvent::SpellCopied`): the copy is the extra object, its
    /// controller the extra player.
    pub fn copies(who: Who, spell: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::copied(who, spell))
    }
    /// "Whenever [who] cast(s) or copies a [filter] spell" (rules 707.10,
    /// 603.2; the magecraft ability word, 207.2c): a cast (601.2i) or a
    /// copy put onto the stack (707.10, `GameEvent::SpellCopied`). The
    /// spell or copy is the extra object, its caster or controller the
    /// extra player.
    pub fn casts_or_copies(who: Who, spell: ObjectFilter) -> Trigger {
        Trigger::AnyOf(vec![
            Trigger::On(EventFilter::cast(who, spell.clone())),
            Trigger::On(EventFilter::copied(who, spell)),
        ])
    }
    /// "Whenever [who] cast(s) [their / your] [nth] [filter] spell each
    /// turn" (rule 601.2i): the spell is the nth matching spell that player
    /// cast this turn. The spell is the extra object, the caster the extra
    /// player.
    pub fn casts_nth(who: Who, spell: ObjectFilter, nth: u32) -> Trigger {
        Trigger::On(EventFilter::cast(who, spell).nth(nth))
    }
    /// "Whenever [filter] becomes the target of a spell or ability [an
    /// opponent] controls" (ward, 702.21a): the spell or ability is the
    /// extra object, its controller the extra player.
    pub fn targeted(what: ObjectFilter, by: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Targeted).object(what).by(by))
    }
    /// "Whenever [filter] deals N or more damage" (rules 120.4d / 603.2c):
    /// all the damage a source deals at once (one instruction or combat
    /// damage step, to however many recipients) counted together, once
    /// (`GameEvent::SourceDealtDamage`); the source is the extra object,
    /// the total `Amount::EventAmount`.
    pub fn deals_damage_at_least(source: ObjectFilter, n: i32) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::SourceDealtDamage)
                .source(source)
                .with(EventPredicate::AmountAtLeast(n)),
        )
    }
    /// "Whenever [filter] deals [combat / noncombat] damage to [a player /
    /// an opponent / a creature / anything]": the source is the extra
    /// object (the creature dealt damage, for `DamageRecipient::Creature`),
    /// the player (if any) the extra player, the damage
    /// `Amount::EventAmount` (rule 120.9: only the damage that source
    /// dealt). Rules 510.2 / 603.2c: dealing damage to anything is one
    /// event for all the damage the source deals at the same time (split
    /// among blockers, or one instruction to several recipients), so
    /// `DamageRecipient::Anything` triggers once, on the total.
    pub fn deals_damage(
        source: ObjectFilter,
        combat: Option<bool>,
        to: DamageRecipient,
    ) -> Trigger {
        let kind = match to {
            DamageRecipient::Anything => EventKind::SourceDealtDamage,
            _ => EventKind::DamageDealt,
        };
        let mut f = EventFilter::new(kind).source(source);
        if let Some(c) = combat {
            f = f.with(EventPredicate::Combat(c));
        }
        match to {
            DamageRecipient::Player(who) => f = f.by(who),
            DamageRecipient::Creature => f = f.object(ObjectFilter::creature()),
            DamageRecipient::Anything => {}
        }
        Trigger::On(f)
    }
    /// "Whenever [you / an opponent] gain(s) life [for the first time each
    /// turn]": the amount is `Amount::EventAmount`, the player the extra
    /// player.
    pub fn gains_life(who: Who, first_each_turn: bool) -> Trigger {
        let f = EventFilter::life_gained(who);
        Trigger::On(if first_each_turn { f.nth(1) } else { f })
    }
    /// "Whenever damage that would be dealt to [you] is prevented" (rule
    /// 615.13): the amount prevented is `Amount::EventAmount`, the player
    /// the extra player.
    pub fn damage_prevented(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::DamagePrevented).by(who))
    }
    /// "Whenever [an opponent] loses life": the amount is
    /// `Amount::EventAmount`, the player the extra player.
    pub fn loses_life(who: Who) -> Trigger {
        Trigger::On(EventFilter::life_lost(who))
    }
    /// "Whenever [you / an opponent] draw(s) a card" / "your second card
    /// each turn" (`nth`): the player is the extra player.
    pub fn draws(who: Who, nth: Option<u32>) -> Trigger {
        let f = EventFilter::drew(who);
        Trigger::On(match nth {
            Some(n) => f.nth(n),
            None => f,
        })
    }
    /// "Whenever [an opponent] discards a card" (rule 701.9): the card in
    /// the graveyard is the extra object, the player the extra player.
    pub fn discards(who: Who) -> Trigger {
        Trigger::On(EventFilter::discarded(who))
    }
    /// "Whenever [a player] put(s) one or more [kind] counters on
    /// [filter]" (`by`, rule 122.6a; `Who::Any` for "whenever ... are
    /// put on"): the permanent is the extra object, the number
    /// `Amount::EventAmount`.
    pub fn counters_put(on: ObjectFilter, counter: CounterKind, by: Who) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::CountersPut)
                .object(on)
                .with(EventPredicate::Counter(counter))
                .by(by),
        )
    }
    /// "Whenever one or more [kind] counters are removed from [filter]" /
    /// "when the last [kind] counter is removed from [filter]" (`last`):
    /// the object is the extra object, the number removed
    /// `Amount::EventAmount`.
    pub fn counters_removed(from: ObjectFilter, counter: CounterKind, last: bool) -> Trigger {
        let f = EventFilter::new(EventKind::CountersRemoved)
            .object(from)
            .with(EventPredicate::Counter(counter));
        Trigger::On(if last {
            f.with(EventPredicate::LastCounter)
        } else {
            f
        })
    }
    /// "When you remove the last [kind] counter from [filter]" (rules
    /// 122.1 / 603.2): only when the ability's controller removed it — paid
    /// a cost removing it or controlled the effect that did
    /// (`GameEvent::CountersRemoved`'s `by`).
    pub fn you_remove_last_counter(from: ObjectFilter, counter: CounterKind) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::CountersRemoved)
                .object(from)
                .with(EventPredicate::Counter(counter))
                .with(EventPredicate::LastCounter)
                .by(Who::You),
        )
    }
    /// "Whenever a [kind] counter is removed from [filter]" (rule 603.2c:
    /// once for each counter removed): the object is the extra object.
    pub fn a_counter_removed(from: ObjectFilter, counter: CounterKind) -> Trigger {
        Trigger::EachCounter(
            EventFilter::new(EventKind::CountersRemoved)
                .object(from)
                .with(EventPredicate::Counter(counter)),
        )
    }
    /// "Whenever [a player puts] a [kind] counter [is put] on [filter]"
    /// (rules 122.6a, 603.2c: once for each counter put): the permanent is
    /// the extra object.
    pub fn a_counter_put(on: ObjectFilter, counter: CounterKind, by: Who) -> Trigger {
        Trigger::EachCounter(
            EventFilter::new(EventKind::CountersPut)
                .object(on)
                .with(EventPredicate::Counter(counter))
                .by(by),
        )
    }
    /// "When the Nth [kind] counter is put on [filter]" (rule 122.7): it had
    /// fewer than N before the counters were put on it and N or more after.
    pub fn nth_counter_put(on: ObjectFilter, counter: CounterKind, n: u32) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::CountersPut)
                .object(on)
                .with(EventPredicate::Counter(counter))
                .with(EventPredicate::NthCounter(n)),
        )
    }
    /// "Whenever [filter] becomes tapped" (rule 701.26a): the permanent is
    /// the extra object.
    pub fn becomes_tapped(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Tapped).object(what))
    }
    /// "Whenever [filter] becomes untapped" (rule 701.26b).
    pub fn becomes_untapped(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Untapped).object(what))
    }
    /// "Whenever [filter] phases out" (rule 603.10b: it looks back in
    /// time), directly or indirectly (702.26g).
    pub fn phases_out(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::PhasedOut).object(what))
    }
    /// "Whenever [filter] phases in" (rule 702.26c).
    pub fn phases_in(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::PhasedIn).object(what))
    }
    /// "Whenever [filter Vehicle] becomes crewed" (rule 702.122): as its
    /// crew ability resolves; the Vehicle is the extra object, and
    /// `Amount::EventAmount` how many creatures crewed it.
    pub fn becomes_crewed(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Crewed).object(what))
    }
    /// "When [filter card] is put into [a] graveyard from [zone]": the card
    /// in the graveyard is the extra object. A trigger that can't happen on
    /// the battlefield ("from your library") works from the graveyard
    /// (rule 113.6k; the ability is `from_graveyard`).
    pub fn put_into_graveyard_from(what: ObjectFilter, from: FilterZone) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::ZoneChange)
                .from(from)
                .to(FilterZone::Graveyard)
                .object(what),
        )
    }
    /// "Whenever a spell or ability [you] control(s) counters a spell"
    /// (rule 603.10e: looks back at the countered spell): the spell
    /// is the extra object.
    pub fn counters_spell(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::SpellCountered).by(who))
    }
    /// "Whenever a mana ability of [filter] resolves" (rule 608.2p: it
    /// triggers once the ability has resolved; 605.1b: it isn't itself a
    /// mana ability unless it adds mana): the amount of mana it produced is
    /// `Amount::EventAmount`.
    pub fn mana_ability_resolves(source: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::ManaAbilityResolved).source(source))
    }
    /// "Whenever you reveal a [filter] card this way" (rules 603.11 /
    /// 607.2h): linked to this object's `RevealFirstDrawEachTurn`, it
    /// triggers only on cards revealed because of that static ability.
    pub fn revealed_this_way(what: ObjectFilter) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::RevealedAsDrawn)
                .source(ObjectFilter::attached_self())
                .object(what),
        )
    }
    /// "Whenever [who] shuffles their library" (rules 701.24e-f: even a
    /// library of zero or one cards; once per shuffle).
    pub fn shuffles(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Shuffled).by(who))
    }
    /// "Whenever [who] scry" (rule 701.22d): once the scry is complete,
    /// even if some or all of it was impossible; never for scry 0 (701.22b).
    pub fn scries(who: Who) -> Trigger {
        Trigger::On(EventFilter::scried(who))
    }
    /// "Whenever [who] surveil" (rule 701.25d): once the surveil is
    /// complete, even if some or all of it was impossible; never for surveil
    /// 0 (701.25c).
    pub fn surveils(who: Who) -> Trigger {
        Trigger::On(EventFilter::surveilled(who))
    }
    /// "Whenever [who] get(s) one or more [kind] counters" (rule 122.6: the
    /// player the counters are put on, whoever puts them; "whenever you get
    /// one or more {E}", 107.14): once for each instruction giving them
    /// (603.2c), however many it gives.
    pub fn gets_counters(who: Who, counter: CounterKind) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::CountersPut)
                .with(EventPredicate::CountersOnPlayer(who))
                .with(EventPredicate::Counter(counter)),
        )
    }
    /// "Whenever [who] proliferate(s)" (rule 701.34a): once for each
    /// proliferate, even one in which nothing was chosen.
    pub fn proliferates(who: Who) -> Trigger {
        Trigger::On(EventFilter::proliferated(who))
    }
    /// "When one or more of [who] are dealt combat damage" (rules 510.2:
    /// combat damage is dealt simultaneously; 603.2c: "one or more"
    /// triggers once for the whole event): once per combat damage step in
    /// which damage was dealt to such a player.
    pub fn players_dealt_combat_damage(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::PlayersDealtCombatDamage).by(who))
    }
    /// "Whenever [you / a player] activate(s) an ability [that isn't a mana
    /// ability]" or, with `loyalty_only`, "a loyalty ability" (rules 602.2b
    /// / 601.2i: it triggers once the ability is activated; 606.2: an
    /// ability with a loyalty symbol in its cost). The player is the extra
    /// player; `Amount::EventAmount` is the number of loyalty counters
    /// removed to activate it (606.4).
    pub fn activates_ability(who: Who, loyalty_only: bool) -> Trigger {
        let f = EventFilter::new(EventKind::AbilityActivated).by(who);
        Trigger::On(if loyalty_only {
            f.with(EventPredicate::LoyaltyAbility)
        } else {
            f
        })
    }
    /// "Whenever [who] searches [their / a] library" (rule 701.23a; with
    /// `own`, only their own library): the searching player is the extra
    /// player.
    pub fn searches_library(who: Who, own: bool) -> Trigger {
        let f = EventFilter::new(EventKind::Searched).by(who);
        Trigger::On(if own {
            f.with(EventPredicate::OwnLibrary)
        } else {
            f
        })
    }
    /// "Whenever [filter] is dealt damage" (rules 120.3, 603.2c): once for
    /// each permanent dealt damage, for all the damage dealt to it at the
    /// same time, however many sources dealt it
    /// (`GameEvent::RecipientDealtDamage`); the permanent is the extra
    /// object, the total damage `Amount::EventAmount`.
    pub fn dealt_damage(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::RecipientDealtDamage).object(what))
    }
    /// "Whenever [who] is/are dealt [combat / noncombat] damage" (rules 120.3,
    /// 603.2c): once for each player dealt damage, for all the damage dealt to
    /// them at the same time (`GameEvent::RecipientDealtDamage`); the player
    /// is `PlayerRef::Triggering`, the total damage `Amount::EventAmount`.
    /// "Whenever a source deals damage to [who]" is per source:
    /// `EventFilter::player_dealt_damage` with a `source`.
    pub fn player_dealt_damage(who: Who, combat: Option<bool>) -> Trigger {
        let f = EventFilter::new(EventKind::RecipientDealtDamage).by(who);
        Trigger::On(match combat {
            Some(c) => f.with(EventPredicate::Combat(c)),
            None => f,
        })
    }

    /// "Whenever [filter] is tapped for [type of] mana" (rule 106.12a): the
    /// permanents, the type of mana, if it names one, and what must be true
    /// meanwhile.
    /// `chosen_color` is the trigger source's chosen color (rule 607.2d).
    pub(crate) fn tapped_for_mana(
        &self,
        chosen_color: Option<crate::mana::Color>,
    ) -> Option<TappedForMana<'_>> {
        let tapped = |what, mana| TappedForMana {
            what,
            mana,
            during: vec![],
            by_any_ability: false,
        };
        match self {
            Trigger::TappedForMana(what) => Some(tapped(what, None)),
            Trigger::TappedForManaOfType { what, mana } => Some(tapped(what, Some(*mana))),
            Trigger::TappedForManaOfChosenColor(what) => {
                chosen_color.map(|c| tapped(what, Some(ManaType::from_color(c))))
            }
            Trigger::CausesYouToAddManaOfChosenColor(what) => chosen_color.map(|c| TappedForMana {
                by_any_ability: true,
                ..tapped(what, Some(ManaType::from_color(c)))
            }),
            Trigger::While { trigger, condition } => {
                let mut t = trigger.tapped_for_mana(chosen_color)?;
                t.during.push(condition);
                Some(t)
            }
            _ => None,
        }
    }

    /// Whether this is "when you cast this spell" (rule 113.6k), alone or
    /// as one of its trigger events ("when you cast this spell and
    /// whenever this creature attacks": that part works on the stack).
    pub(crate) fn is_cast_this_spell(&self) -> bool {
        match self {
            Trigger::While { trigger, .. } => trigger.is_cast_this_spell(),
            Trigger::AnyOf(triggers) => triggers.iter().any(Trigger::is_cast_this_spell),
            Trigger::On(f) => {
                f.kind == EventKind::SpellCast && f.object_filter().is_some_and(|o| o.is_itself())
            }
            _ => false,
        }
    }
}

/// What "whenever [these] are tapped for [type of] mana while [conditions]"
/// watches for (rule 106.12a).
pub(crate) struct TappedForMana<'a> {
    pub what: &'a ObjectFilter,
    pub mana: Option<ManaType>,
    pub during: Vec<&'a Condition>,
    /// It watches for any ability of theirs that has its controller add
    /// mana, instead of for tapping them for mana.
    pub by_any_ability: bool,
}

/// One mode of a modal spell (rule 700.2).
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
pub struct SpellMode {
    pub targets: Vec<TargetSpec>,
    pub effect: Effect,
    /// Rule 700.2h: a cost listed before the mode's effect: an additional
    /// cost paid as the spell is cast if this mode is chosen (601.2b,
    /// 601.2f-h; tiered, 702.183a).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<ManaCost>,
    /// Rules 700.2i / 107.18: the pawprint symbols ({P}) listed for this
    /// mode, counted against the spell's `pawprint_budget`; 0 for a
    /// bulleted mode.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub pawprints: u32,
}

/// A static ability, or one saved in an older shape: the unit
/// `"MayBeginGameOnBattlefield"` from before it had terms.
fn static_or_saved<'de, D: serde::Deserializer<'de>>(d: D) -> Result<StaticAbility, D::Error> {
    #[derive(Deserialize)]
    enum Unit {
        MayBeginGameOnBattlefield,
    }
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Unit(Unit),
        Now(Box<StaticAbility>),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Unit(Unit::MayBeginGameOnBattlefield) => {
            StaticAbility::may_begin_game_on_battlefield()
        }
        Saved::Now(st) => *st,
    })
}

fn next_upkeep() -> crate::state::DelayedAt {
    crate::state::DelayedAt::NextUpkeep
}

fn is_zero_u32(n: &u32) -> bool {
    *n == 0
}

impl SpellMode {
    /// A mode with these targets and this effect, and no cost of its own.
    pub fn new(targets: Vec<TargetSpec>, effect: Effect) -> SpellMode {
        SpellMode {
            // Rule 601.2c: a target after "up to N target ...".
            targets: TargetSpec::places(targets),
            effect,
            cost: None,
            pawprints: 0,
        }
    }
}

impl SpellAbility {
    /// The text of an instant or sorcery that isn't modal: these targets
    /// and this effect (rule 113.3a).
    pub fn new(targets: Vec<TargetSpec>, effect: Effect) -> SpellAbility {
        SpellAbility {
            // Rule 601.2c: a target after "up to N target ...".
            targets: TargetSpec::places(targets),
            effect,
            modes: vec![],
            choose: 0,
            choose_x: false,
            same_mode_repeatable: false,
            choose_min: None,
            choose_more_if: None,
            choose_more_min: None,
            modes_chosen_by_opponent: false,
            pawprint_budget: None,
        }
    }

    /// A modal spell's text: its modes, one of which is chosen (rule
    /// 700.2a) unless the other fields say otherwise.
    pub fn modal(modes: Vec<SpellMode>) -> SpellAbility {
        SpellAbility {
            modes,
            ..SpellAbility::new(vec![], Effect::Sequence(vec![]))
        }
    }
}

/// The text of an instant or sorcery (rule 113.3a). A modal spell
/// ("Choose one —", rule 700.2) lists its modes instead.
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
pub struct SpellAbility {
    pub targets: Vec<TargetSpec>,
    pub effect: Effect,
    pub modes: Vec<SpellMode>,
    /// Rule 700.2d: how many modes are chosen ("Choose two —"); 0 or 1
    /// means one.
    #[serde(default)]
    pub choose: u32,
    /// Rules 700.2d / 107.3a: "Choose X —": as many modes (`CastSpell.modes`)
    /// as the X chosen for the spell, none for 0. `choose` and `choose_min`
    /// don't apply.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub choose_x: bool,
    /// Rule 700.2d: "You may choose the same mode more than once."
    #[serde(default)]
    pub same_mode_repeatable: bool,
    /// Rule 700.2d: the fewest modes that may be chosen when that's fewer
    /// than `choose` ("choose one or both": 1 of 2; "choose up to four": 1
    /// of 4); `None` means exactly `choose`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choose_min: Option<u32>,
    /// Rule 700.2d: "Choose one. If [condition], choose [both / N]
    /// instead": when the condition holds as the spell is cast (judged with
    /// the choices made while proposing it: X, kicker, 601.2b), exactly this
    /// many modes are chosen rather than `choose`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choose_more_if: Option<(crate::effect::Condition, u32)>,
    /// Rule 700.2d: with `choose_more_if`, the fewest modes chosen when its
    /// condition holds, when that's fewer than its number ("choose one or
    /// more instead": 1); `None` means exactly that many.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choose_more_min: Option<u32>,
    /// Rule 700.2e: "An opponent chooses one —": the caster's opponent
    /// chooses the mode as the spell is cast (`Decision::ChooseSpellMode`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modes_chosen_by_opponent: bool,
    /// Rule 700.2i: "Choose up to N {P} worth of modes": any number of
    /// modes (`CastSpell.modes`, none included, 107.1c) whose pawprints
    /// (`SpellMode::pawprints`) total at most N, each repeatable as
    /// `same_mode_repeatable` allows (700.2d). `choose` and `choose_min`
    /// don't apply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pawprint_budget: Option<u32>,
}

/// A keyword ability that isn't a `Keyword` flag, as a filter asks about it
/// ("a card with flashback", "if it has unearth"): rule 702.1, an object
/// has it whether printed or granted by an effect (613.1f), so its current
/// abilities count.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum KeywordAbility {
    /// Flashback (rule 702.34a).
    Flashback,
    /// Warp (rule 702.185a).
    Warp,
    /// Disguise (rule 702.168a), with or without a cost reduction.
    Disguise,
    /// Unearth (rule 702.84a).
    Unearth,
    /// Encore (rule 702.141a).
    Encore,
    /// Foretell (rule 702.143a): "spells that have foretell", "card with
    /// foretell".
    Foretell,
    /// Disturb (rule 702.146a).
    Disturb,
    /// Evoke (rule 702.74a).
    Evoke,
    /// Mutate (rule 702.140a): "creature card with mutate".
    Mutate,
    /// Kicker (rule 702.33a), of any cost.
    Kicker,
    /// Cascade (rule 702.85a): "a spell with cascade", printed or granted.
    Cascade,
    /// Skulk (rule 702.118): "if a creature you control has skulk".
    Skulk,
    /// Escape (rule 702.138a).
    Escape,
    /// Cycling (rule 702.29a), typecycling included (702.29f: "cards with
    /// cycling" includes cards with typecycling).
    Cycling,
    /// Equip (rule 702.6a), in any of its forms.
    Equip,
    /// Embalm (rule 702.128a): "a creature card with eternalize or embalm".
    Embalm,
    /// Eternalize (rule 702.129a).
    Eternalize,
    /// Awaken (rule 702.113a): its spell ability has the target chosen
    /// only when its awaken cost is paid (`CardDefinition::awaken`).
    Awaken,
    /// Soulbond (rule 702.95a): "a creature with soulbond".
    Soulbond,
    /// Suspend (rule 702.62a): "a card with suspend"; with a time counter
    /// on it in exile, it's suspended (702.62b, `ObjectFilter::suspended`).
    Suspend,
    /// Umbra armor (rule 702.89a): "Auras ... have umbra armor".
    UmbraArmor,
    /// Flanking (rule 702.25a): "a creature without flanking".
    Flanking,
    /// Rampage (rule 702.23a), of any number.
    Rampage,
    /// Morph (rule 702.37a), megamorph included (702.37b).
    Morph,
    /// Frenzy (rule 702.68a), of any N.
    Frenzy,
    /// Poisonous (rule 702.70a), of any N.
    Poisonous,
    /// Absorb (rule 702.64a), of any N.
    Absorb,
    /// Landwalk (rule 702.14a), of any kind: the five basic landwalk
    /// keywords and `Ability::Landwalk`.
    Landwalk,
    /// "Bands with other" of any quality (rule 702.22b), which banding
    /// itself isn't: "loses all 'bands with other' abilities".
    BandsWithOther,
    /// Level up (rule 702.87a): "each creature you control with level up".
    LevelUp,
    /// Madness (rule 702.35a), of any cost: "if it has madness".
    Madness,
    /// Fading (rule 702.32a), of any N: "each permanent with fading".
    Fading,
    /// Vanishing (rule 702.63a), with an N or without: "if that creature
    /// doesn't have vanishing".
    Vanishing,
    /// Modular (rule 702.43a), of any N: "each creature you control with
    /// modular".
    Modular,
    /// Cumulative upkeep (rule 702.24a), of any cost: "target enchantment
    /// that doesn't have cumulative upkeep".
    CumulativeUpkeep,
    /// Power-up (rule 702.193a): "the power-up cost of the first power-up
    /// ability you activate".
    PowerUp,
    /// Freerunning (rule 702.173a), of any cost: "a spell that has
    /// freerunning", "card with freerunning".
    Freerunning,
    /// Ward (rule 702.21a), of any cost: "permanents ... lose ward".
    Ward,
    /// Protection (rule 702.16a), from anything: "permanents ... lose
    /// protection".
    Protection,
}

impl KeywordAbility {
    /// The serde default of `StaticAbility::AlternativeActivationCost`'s
    /// keyword (saved before it covered cycling).
    pub fn equip() -> KeywordAbility {
        KeywordAbility::Equip
    }
}

impl KeywordAbility {
    /// Whether `ability` is an instance of this keyword.
    pub fn is(self, ability: &Ability) -> bool {
        // One granted by another object is the same keyword (702.1): who
        // granted it is only for its text to name (201.5a).
        if let Ability::Triggered(TriggeredAbility {
            granted_by: Some(_),
            ..
        })
        | Ability::Activated(ActivatedAbility {
            granted_by: Some(_),
            ..
        }) = ability
        {
            return self.is(&ability.without_granter());
        }
        match self {
            KeywordAbility::Flashback => matches!(ability, Ability::Flashback(_)),
            KeywordAbility::Warp => matches!(ability, Ability::Warp { .. }),
            KeywordAbility::Disguise => ability.is_disguise(),
            KeywordAbility::Unearth => {
                matches!(ability, Ability::Unearth(_) | Ability::UnearthWith(_))
            }
            KeywordAbility::Encore => matches!(ability, Ability::Encore(_)),
            KeywordAbility::Foretell => matches!(ability, Ability::Foretell(_)),
            KeywordAbility::Disturb => matches!(ability, Ability::Disturb(_)),
            KeywordAbility::Evoke => matches!(ability, Ability::Evoke(_)),
            KeywordAbility::Freerunning => matches!(ability, Ability::Freerunning { .. }),
            // Rule 702.21a: the triggered ability `Ability::ward` marks.
            KeywordAbility::Ward => matches!(ability, Ability::Triggered(t) if t.ward),
            KeywordAbility::Protection => matches!(
                ability,
                Ability::ProtectionFrom(_)
                    | Ability::ProtectionKeepingAuras { .. }
                    | Ability::ProtectionKeepingAttached { .. }
            ),
            KeywordAbility::Cascade => crate::mechanics::cascade::is_cascade(ability),
            KeywordAbility::Mutate => matches!(ability, Ability::Mutate(_)),
            KeywordAbility::Escape => matches!(ability, Ability::Escape { .. }),
            KeywordAbility::Cycling => matches!(ability, Ability::Cycling { .. }),
            KeywordAbility::Equip => crate::mechanics::equip::is_equip(ability),
            KeywordAbility::Embalm => matches!(ability, Ability::Embalm(_)),
            KeywordAbility::Eternalize => matches!(ability, Ability::Eternalize { .. }),
            KeywordAbility::Awaken => {
                matches!(ability, Ability::Spell(sa) if sa.targets.iter().any(|t| t.awaken))
            }
            KeywordAbility::Kicker => {
                matches!(
                    ability,
                    Ability::Kicker(_) | Ability::Multikicker(_) | Ability::KickerCost(_)
                )
            }
            // Rule 702.118b: skulk's restriction, as `Ability::skulk` builds it.
            KeywordAbility::Skulk => *ability == Ability::skulk(),
            // Rule 702.95a: either of its two triggered abilities.
            KeywordAbility::Soulbond => crate::mechanics::soulbond::is_soulbond(ability),
            KeywordAbility::Suspend => matches!(ability, Ability::Suspend(_)),
            // Rule 702.89a: the replacement as `Ability::umbra_armor` builds it.
            KeywordAbility::UmbraArmor => *ability == Ability::umbra_armor(),
            KeywordAbility::Flanking => crate::mechanics::flanking::is_flanking(ability),
            KeywordAbility::Rampage => crate::mechanics::rampage::is_rampage(ability),
            KeywordAbility::Morph => matches!(ability, Ability::Morph { .. }),
            KeywordAbility::Frenzy => crate::mechanics::frenzy::is_frenzy(ability),
            KeywordAbility::Poisonous => crate::mechanics::poisonous::is_poisonous(ability),
            KeywordAbility::Absorb => crate::mechanics::absorb::is_absorb(ability),
            KeywordAbility::Landwalk => crate::mechanics::landwalk::is_landwalk(ability),
            KeywordAbility::BandsWithOther => matches!(ability, Ability::BandsWithOther(_)),
            KeywordAbility::LevelUp => matches!(ability, Ability::Activated(a) if a.level_up),
            KeywordAbility::Madness => matches!(ability, Ability::Madness(_)),
            KeywordAbility::Fading => crate::mechanics::fading::is_fading(ability),
            KeywordAbility::Vanishing => crate::mechanics::vanishing::is_vanishing(ability),
            KeywordAbility::Modular => crate::mechanics::modular::is_modular(ability),
            KeywordAbility::CumulativeUpkeep => {
                crate::mechanics::cumulative_upkeep::is_cumulative_upkeep(ability)
            }
            KeywordAbility::PowerUp => matches!(ability, Ability::Activated(a) if a.power_up),
        }
    }
}

/// Whose spells and abilities `StaticAbility::CantCauseYouTo` is about.
#[derive(
    Copy,
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum Causes {
    /// "Spells and abilities your opponents control".
    #[default]
    OpponentsSpellsAndAbilities,
    /// "Triggered abilities you control" (rule 603), delayed and reflexive
    /// ones included.
    YourTriggeredAbilities,
}

/// What `StaticAbility::CantCauseYouTo` forbids.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum CausedAction {
    Discard,
    Sacrifice,
    Exile,
}

/// What `StaticAbility::EntersOnlyIf` asks for.
#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum EntryAction {
    /// Sacrifice permanents (rule 701.21).
    Sacrifice,
    /// Discard cards from hand (rule 701.9).
    Discard,
    /// Exile cards from its controller's graveyard (rule 701.13): exactly
    /// that many ("if you can't", none are).
    ExileFromGraveyard,
}

/// "Suspend N—[cost]" (rule 702.62a): how many time counters the card is
/// exiled with, and what suspending it costs.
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
pub struct SuspendCost {
    /// N; `None` is "Suspend X—[cost with {X}]. X can't be 0": N is the X
    /// chosen as the card is suspended (107.3), at least 1.
    pub count: Option<u32>,
    pub cost: crate::mana::ManaCost,
}

/// "Evoke [cost]" (rule 702.74a): its mana, and the parts that aren't mana
/// ("Evoke—Exile a white card from your hand"), named in the payment like an
/// additional cost's and paid only with it.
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
pub struct EvokeCost {
    pub cost: crate::mana::ManaCost,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub additional: Vec<Cost>,
}

/// A keyword's cost (rule 118.9: an alternative cost may be listed in a
/// keyword or applied by another effect).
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
pub enum KeywordCost {
    /// The cost printed after the keyword ("Flashback {2}{R}").
    Mana(ManaCost),
    /// "The [keyword] cost is equal to its mana cost" (a keyword a static
    /// ability grants, 613.1f); rule 118.6: a card with no mana cost has an
    /// unpayable one.
    ItsManaCost,
    /// "Its [keyword] cost is equal to its mana cost reduced by {N}" (rule
    /// 118.7a: only generic mana is reduced; 118.6: a card with no mana
    /// cost has an unpayable one).
    ItsManaCostLess(u32),
    /// "[Keyword] {X}, where X is its mana value" (rule 202.3): that much
    /// generic mana, {0} for a card with no mana cost.
    ItsManaValue,
}

impl KeywordCost {
    /// The cost for a card with these characteristics; `None` if it can't
    /// be paid (118.6).
    pub fn for_card(&self, card: &crate::card::CardDefinition) -> Option<ManaCost> {
        match self {
            KeywordCost::Mana(cost) => Some(cost.clone()),
            KeywordCost::ItsManaCost => card.mana_cost.clone(),
            KeywordCost::ItsManaCostLess(n) => card.mana_cost.clone().map(|mut c| {
                crate::engine::casting::reduce_generic(&mut c, *n);
                c
            }),
            KeywordCost::ItsManaValue => {
                let mana = crate::mana::ManaSymbol::Generic(card.mana_value());
                Some(ManaCost::from(vec![mana]))
            }
        }
    }
}

impl std::fmt::Display for KeywordCost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            KeywordCost::Mana(cost) => write!(f, "{cost}"),
            KeywordCost::ItsManaCost => {
                f.write_str(&crate::i18n::tr!("keyword-cost-its-mana-cost"))
            }
            KeywordCost::ItsManaCostLess(n) => f.write_str(&crate::i18n::tr!(
                "keyword-cost-its-mana-cost-less",
                count = *n
            )),
            KeywordCost::ItsManaValue => {
                f.write_str(&crate::i18n::tr!("keyword-cost-its-mana-value"))
            }
        }
    }
}

#[allow(clippy::large_enum_variant)]
/// A replicate cost (rule 702.56a).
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
pub enum ReplicateCost {
    /// "Replicate [cost]".
    Mana(ManaCost),
    /// "The replicate cost is equal to its mana cost" (an {X} in it is the
    /// X chosen for the spell).
    ItsManaCost,
    /// "Replicate—[costs]" (rule 118.8), not all of it mana ("Tap an
    /// untapped Horror you control", "Pay {E}{E}{E}").
    Costs(Vec<Cost>),
}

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
#[walk(node = ability)]
pub enum Ability {
    Keyword(Keyword),
    /// Kicker [cost] (rule 702.33).
    Kicker(ManaCost),
    /// Multikicker [cost] (rule 702.33c): a kicker cost that may be paid
    /// any number of times (`AdditionalCost::Kicker { times }`).
    Multikicker(ManaCost),
    /// Replicate [cost] (rule 702.56a): an optional additional cost paid any
    /// number of times (`AdditionalCost::Replicate`), the spell copied once
    /// for each time (`mechanics::replicate`).
    Replicate(ReplicateCost),
    /// "As an additional cost to cast this spell, you may pay [cost] any
    /// number of times" (rule 118.8), chosen with
    /// `AdditionalCost::Repeatable`; how many times is
    /// `Quantity::TimesPaid` (`mechanics::repeatable_cost`).
    RepeatableAdditionalCost(ManaCost),
    /// Squad [costs] (rule 702.157a): an additional cost that may be paid
    /// any number of times, one of the spell's `AdditionalCost::Repeatable`
    /// costs. Written with `CardDefinition::squad`, which also adds its
    /// "when this creature enters" triggered ability (`mechanics::squad`).
    Squad(Vec<Cost>),
    /// Buyback [costs] (rule 702.27a): an optional additional cost
    /// (`AdditionalCost::Buyback`); paid, the spell goes to its owner's hand
    /// as it resolves (`mechanics::buyback`).
    Buyback(Vec<Cost>),
    /// Splice onto [quality] [costs] (rule 702.47a): this card in hand may be
    /// revealed as its owner casts a spell matching `onto`
    /// (`AdditionalCost::Splice`), which then has this card's text for these
    /// additional costs (`mechanics::splice`).
    Splice {
        onto: ObjectFilter,
        costs: Vec<Cost>,
    },
    /// Rules 702.47a / 702.47c: text a spell has from the card called `name`
    /// spliced onto it, for the splice cost `costs`; gone once the spell
    /// leaves the stack (702.47e). Never printed on a card.
    Spliced {
        name: String,
        costs: Vec<Cost>,
        text: Box<SpellAbility>,
    },
    /// Entwine [costs] (rule 702.42a): all of the modal spell's modes may be
    /// chosen, for these additional costs (`mechanics::entwine`).
    Entwine(Vec<Cost>),
    /// "[Quality] offering" (rule 702.48a): a permanent matching this may be
    /// sacrificed as an additional cost (`AdditionalCost::Offering`), which
    /// reduces the total cost by its mana cost and lets the spell be cast
    /// any time an instant could be (`mechanics::offering`).
    Offering(ObjectFilter),
    /// "Kicker—[costs]" (rule 702.33a) with a cost that isn't only mana
    /// ("Kicker—Sacrifice an artifact or creature"): chosen like any kicker
    /// (`AdditionalCost::Kicker` / `KickerAt`), the objects its costs need
    /// named in the payment like any additional cost's.
    KickerCost(Vec<Cost>),
    /// Offspring [cost] (rule 702.175a): "You may pay an additional [cost]
    /// as you cast this spell", chosen in the payment with
    /// `AdditionalCost::Offspring` (its position among the card's offspring
    /// abilities, 702.175b). Written with `CardDefinition::offspring`, which
    /// also adds its "when this permanent enters, if its offspring cost was
    /// paid" triggered ability.
    Offspring(ManaCost),
    Activated(ActivatedAbility),
    Triggered(TriggeredAbility),
    Static(#[serde(deserialize_with = "static_or_saved")] StaticAbility),
    Spell(SpellAbility),
    /// "Enchant [filter]" (rule 702.5a): what this Aura can target and enchant.
    Enchant(ObjectFilter),
    /// "Enchant player" / "Enchant opponent" (rule 702.5d): the Aura
    /// targets and is attached to a player matching the filter, never a
    /// permanent.
    EnchantPlayer(crate::target::ControllerFilter),
    /// "Equip [cost]" (rule 702.6a): attach to target creature you control,
    /// as a sorcery.
    Equip(ManaCost),
    /// "As an additional cost to cast this spell, [cost]" (rule 118.8).
    AdditionalCost(Cost),
    /// Flashback [cost] (rule 702.34a): may be cast from the graveyard for
    /// this cost, and is exiled if it would leave the stack.
    Flashback(KeywordCost),
    /// The part of a flashback cost that isn't mana ("Flashback—{1}{R},
    /// Discard a card", rule 702.34a: the flashback cost is [cost], which
    /// may include other costs): paid only when the spell is cast with
    /// flashback, named in the payment like an additional cost.
    FlashbackAdditionalCost(Cost),
    /// Miracle [cost] (rule 702.94a): its owner may reveal it as they draw
    /// it as the first card of a turn, and then cast it for this cost
    /// (`crate::mechanics::miracle`). (Saved before it could be granted
    /// with a derived cost, it was the mana cost alone.)
    Miracle(#[serde(deserialize_with = "keyword_cost_or_mana")] KeywordCost),
    /// Madness [cost] (rule 702.35a): discarded from a hand, it's
    /// discarded into exile, and its owner may cast it for this cost as the
    /// trigger that follows resolves, or else puts it into their graveyard
    /// (`crate::mechanics::madness`). The cost may be derived ("its madness
    /// cost is equal to its mana cost", granted, 613.1f).
    Madness(#[serde(deserialize_with = "keyword_cost_or_mana")] KeywordCost),
    /// The part of a madness cost that isn't mana ("Madness—{2}{B}, Pay 8
    /// life", rule 702.35a), of the `Madness` before it: paid only when the
    /// spell is cast for that cost, named in the payment like an additional
    /// cost. `CardDefinition::with_madness_costs` builds both.
    MadnessAdditionalCost(Cost),
    /// Affinity for [filter] (rule 702.41a): costs {1} less per matching
    /// permanent you control.
    Affinity(ObjectFilter),
    /// "This spell costs {amount} less to cast for each [filter]" /
    /// "if [condition]".
    CostsLess {
        amount: u32,
        per: Option<ObjectFilter>,
        condition: Option<Condition>,
    },
    /// Hexproof from [quality] (rule 702.11d): can't be targeted by opponents'
    /// spells and abilities whose source matches the filter ("hexproof from
    /// each [characteristic]" is one filter matching any of them, 702.11g).
    HexproofFrom(ObjectFilter),
    /// "Hexproof from activated and triggered abilities" (rule 702.11d):
    /// can't be targeted by abilities opponents control, whatever their
    /// source; their spells can target it.
    HexproofFromAbilities,
    /// "This spell costs {X} less to cast, where X is [amount]" (118.7a).
    CostsLessBy(Amount),
    /// "This spell costs {1} more to cast for each [target beyond the
    /// first]" (rule 601.2f: a cost increase, determined with the chosen
    /// targets): that much generic mana.
    CostsMoreBy(Amount),
    /// "This spell costs [mana symbols] less to cast [for each ...]": the
    /// symbols `times` times over (rules 118.7a-d).
    CostsLessMana {
        mana: ManaCost,
        times: Amount,
    },
    /// "This spell costs [mana symbols] more to cast for each [target
    /// beyond the first]" (rule 601.2f: a cost increase, colored symbols
    /// included, determined with the chosen targets): the symbols `times`
    /// times over (none when `times` is 0 or less).
    CostsMoreMana {
        mana: ManaCost,
        times: Amount,
    },
    /// "You may pay [cost] rather than pay this spell's mana cost [if ...]"
    /// (rule 118.9): chosen with `AlternativeCost::Printed`.
    AlternativeCost {
        cost: ManaCost,
        condition: Option<Condition>,
        /// The parts of the alternative cost that aren't mana (rule 118.9:
        /// "pay 6 life and sacrifice three black creatures", "tap four
        /// untapped creatures you control with flying"), named in the
        /// payment like any additional cost's and paid only with it.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional: Vec<Cost>,
        /// "Spend only mana produced by [sources] to cast it this way"
        /// (rules 118.9, 601.2h): the mana paying the spell cast for this
        /// cost comes only from sources matching the filter (each judged as
        /// it is, or as it last existed: a Treasure sacrificed for the
        /// mana, 608.2h).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spend_only_mana_from: Option<ObjectFilter>,
    },
    /// "You may cast this spell as though it had flash if you pay [cost]
    /// more to cast it": chosen with `AdditionalCost::FlashSurcharge`.
    FlashIfPaying(ManaCost),
    /// "Spend only [colors] mana on X" (rules 107.3, 601.2h): what the X in
    /// this spell's cost, or in its kicker cost, is paid with. How much of a
    /// color was: `Quantity::ManaOfTypeSpentOnX`.
    SpendOnlyColorOnX(crate::mana::XMana),
    /// "Spend only mana produced by [sources] to cast this spell" (rules
    /// 106.6, 601.2h): however it's cast, the mana paying its total cost
    /// comes only from sources matching the filter (each judged as it is,
    /// or as it last existed, 608.2h).
    SpendOnlyManaFrom(ObjectFilter),
    /// Protection from [quality] (rule 702.16): sources matching the filter
    /// can't damage, enchant/equip, block or target this object. One filter
    /// also expresses "protection from each [set of qualities]", which
    /// behaves as a separate protection from each (702.16i).
    ProtectionFrom(ObjectFilter),
    /// Protection from [quality] granted by an effect that "doesn't remove"
    /// the Auras matching `keeps` (rule 702.16n): those Auras stay attached
    /// despite it (state-based actions ignore this protection for them).
    /// "This Aura" (`ObjectFilter::attached_self`) is the one granting it.
    /// Otherwise it's `ProtectionFrom`.
    ProtectionKeepingAuras {
        from: ObjectFilter,
        keeps: ObjectFilter,
    },
    /// Protection from [quality] granted by an Aura whose effect "doesn't
    /// remove [permanents] that are already attached to it" (rule 702.16p):
    /// the Auras and Equipment matching `keeps` that were attached to the
    /// creature when the effect started to apply to it, the granting Aura
    /// among them (`GameObject::already_attached`), stay attached despite
    /// it; others can't become attached. `keeps` is judged for the granting
    /// Aura: "you control" is its controller's. Otherwise it's
    /// `ProtectionFrom`.
    ProtectionKeepingAttached {
        from: ObjectFilter,
        keeps: ObjectFilter,
        /// Engine-internal: the Aura that grants it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        granter: Option<crate::ids::ObjectId>,
    },
    /// "You may cast this card from your graveyard by [costs] in addition
    /// to paying its other costs" (rule 601.3: an effect allowing it to be
    /// cast from another zone, 118.8: with additional costs), e.g.
    /// "removing N counters from among creatures you control"
    /// (`Cost::RemoveCountersFrom`) or "discarding a card"
    /// (`Cost::DiscardCard`). The costs are paid only when it's cast from
    /// the graveyard.
    CastFromGraveyardWithCosts(Vec<Cost>),
    /// "You may cast this card from your graveyard if [condition]" (rule
    /// 601.3: an effect allowing it to be cast from another zone, while the
    /// condition holds as it's cast), judged for its caster with this card
    /// as the source.
    CastFromGraveyardIf(Condition),
    /// "You may cast this card from your graveyard / from exile" (rules
    /// 601.3, 113.6f: the ability functions in that zone): its owner may
    /// cast it from there, following the normal timing rules and paying
    /// its costs. Only `FilterZone::Graveyard` (its owner's),
    /// `FilterZone::Exile` (face up) and `FilterZone::Command` mean anything;
    /// a card that may be cast from several has one for each. Written with `Ability::may_cast_this_from`.
    MayCastThisFrom(crate::target::FilterZone),
    /// "You may cast this spell as though it had flash if [condition]"
    /// (rule 601.3d), judged with the choices made while proposing it:
    /// X, and its targets ("if it targets a permanent you control" is
    /// `Condition::Matches` of `Objects::Target(0)`).
    FlashIf(Condition),
    /// "Cast this spell only [condition]" (rule 604.6: a static ability
    /// that works in any zone the card could be cast from), e.g. "only
    /// during combat before blockers are declared" (506.8).
    CastOnly(Condition),
    /// Plot [cost] (rule 702.170a): from hand, exile it and pay the cost as
    /// a special action (`GameAction::Plot`); cast it free on a later turn.
    /// Granted by a static ability, the cost may be "equal to its mana
    /// cost" (`KeywordCost::ItsManaCost`, 613.1f; 118.6: unpayable without
    /// one).
    Plot(KeywordCost),
    /// Warp [cost] (rule 702.185a): may be cast from hand for this cost
    /// (`AlternativeCost::Warp`); `additional` is the part of the warp cost
    /// that isn't mana ("Warp—{B}, Pay 2 life"), paid only with it. The
    /// permanent is exiled at the next end step and may be cast from exile
    /// later (`mechanics::warp`).
    Warp {
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional: Vec<Cost>,
    },
    /// Blitz [cost] (rule 702.152a): may be cast for this cost
    /// (`AlternativeCost::Blitz`); `additional` is the part of the blitz
    /// cost that isn't mana ("Blitz—{2}{B}{B}, Pay 2 life"), paid only with
    /// it. Written with `CardDefinition::blitz`, which adds the static
    /// ability giving haste and "when this creature dies, draw a card"
    /// (`mechanics::blitz`).
    Blitz {
        #[serde(deserialize_with = "keyword_cost_or_mana")]
        cost: KeywordCost,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional: Vec<Cost>,
    },
    /// Freerunning [cost] (rule 702.173a): may be cast for this cost
    /// (`AlternativeCost::Freerunning`) if an Assassin creature you
    /// controlled dealt combat damage to a player this turn; `additional`
    /// is the part of the cost that isn't mana ("Freerunning—Return a blue
    /// creature you control to its owner's hand"), paid only with it
    /// (`mechanics::freerunning`).
    Freerunning {
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional: Vec<Cost>,
    },
    /// Dash [cost] (rule 702.109a): may be cast from hand for this cost
    /// (`AlternativeCost::Dash`). Written with `CardDefinition::dash`,
    /// which adds the static ability giving haste (`mechanics::dash`).
    Dash(ManaCost),
    /// Mayhem [cost] (rule 702.187b): cast from the graveyard for this cost
    /// (`AlternativeCost::Mayhem`) if discarded this turn; `None` is
    /// "Mayhem" without a cost (702.187c): the card may be played from the
    /// graveyard if discarded this turn (`mechanics::mayhem`).
    Mayhem(Option<KeywordCost>),
    /// Harmonize [cost] (rule 702.180a): cast from its owner's graveyard
    /// for this cost (`AlternativeCost::Harmonize`), tapping up to one
    /// untapped creature its caster controls (`AdditionalCost::Harmonize`)
    /// to reduce the total cost by generic mana equal to its power; exiled
    /// whenever it would leave the stack (`mechanics::harmonize`).
    Harmonize(KeywordCost),
    /// Beam me up [cost] (rule 702.196a): cast from its owner's graveyard
    /// as an instant or sorcery for this cost (`AlternativeCost::BeamMeUp`)
    /// by also returning a creature its caster controls to its owner's
    /// hand (`AdditionalCost::Return`); exiled whenever it would leave the
    /// stack (`mechanics::beam_me_up`). `cant_return`: the permanents that
    /// can't be beamed up to cast a spell this way (702.196b; "Scotty can't
    /// be beamed up to cast a spell this way" is
    /// `ObjectFilter::permanent().granting_source()`), bound to
    /// `granted_by`, the object whose static ability granted it (201.5a).
    BeamMeUp {
        cost: KeywordCost,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cant_return: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        granted_by: Option<crate::ids::ObjectId>,
    },
    /// Companion—[condition] (rule 702.139a): functions outside the game;
    /// revealed before the game if the starting deck meets the condition,
    /// then put into hand for {3} as a special action (116.2g,
    /// `mechanics::companion`). It does nothing in the game.
    Companion(crate::mechanics::companion::CompanionCondition),
    /// Escape—[cost] (rule 702.138a): cast from its owner's graveyard for
    /// this cost (`AlternativeCost::Escape`); `additional` is the part that
    /// isn't mana ("Exile four other cards from your graveyard"), paid only
    /// with it. The card isn't exiled as it leaves the stack; the spell and
    /// the permanent it becomes "escaped" (702.138b, `mechanics::escape`).
    Escape {
        cost: KeywordCost,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional: Vec<Cost>,
    },
    /// Disturb [cost] (rule 702.146a): on a transforming card's front face,
    /// cast transformed from its owner's graveyard for this cost
    /// (`AlternativeCost::Disturb`, `mechanics::disturb`).
    Disturb(KeywordCost),
    /// More Than Meets the Eye [cost] (rule 702.162a): on a double-faced
    /// card's front face, cast converted for this cost
    /// (`AlternativeCost::MoreThanMeetsTheEye`,
    /// `mechanics::more_than_meets_the_eye`).
    MoreThanMeetsTheEye(ManaCost),
    /// Cleave [cost] (rule 702.148a): cast for this cost, the spell has
    /// `cleaved`, its text without the bracketed words (702.148b;
    /// `AlternativeCost::Cleave`, `mechanics::cleave`). Written with
    /// `CardDefinition::with_cleave`.
    Cleave {
        cost: crate::mana::ManaCost,
        cleaved: Box<crate::card::CardDefinition>,
    },
    /// Overload [cost] (rule 702.96a): cast for this cost, the spell has
    /// `overloaded`, its text with "each" for "target" and no targets
    /// (702.96b-c; `AlternativeCost::Overload`, `mechanics::overload`).
    /// Written with `CardDefinition::with_overload`.
    Overload {
        cost: crate::mana::ManaCost,
        overloaded: Box<crate::card::CardDefinition>,
    },
    /// Foretell [cost] (rule 702.143a): from hand, pay {2} and exile it
    /// face down any time you have priority during your turn
    /// (`GameAction::Foretell`); cast it after that turn for this cost
    /// (`AlternativeCost::Foretell`, `mechanics::foretell`).
    /// (Saved before it could be granted with a derived cost, it was the
    /// mana cost alone.)
    Foretell(#[serde(deserialize_with = "keyword_cost_or_mana")] KeywordCost),
    /// Suspend (rule 702.62a): the keyword's first ability, the static
    /// ability letting its owner exile it from hand with N time counters by
    /// paying [cost] (`GameAction::Suspend`, a special action, 116.2f). It
    /// marks the card as having suspend (702.62b). `None` is suspend gained
    /// by a card in exile ("it gains suspend"), with no hand ability. The
    /// keyword's two triggered abilities are separate abilities, added with
    /// it by `CardDefinition::suspend` (`mechanics::suspend`).
    Suspend(Option<SuspendCost>),
    /// "You may cast this card from your graveyard using its [keyword]
    /// ability" (rule 601.3: an effect allowing it to be cast from another
    /// zone): the keyword's alternative cost may be used from the graveyard
    /// too (702.185a for warp).
    CastFromGraveyardUsing(crate::action::AlternativeCost),
    /// "Equip [quality] creature [cost]" (rule 702.6c): an equip ability
    /// whose target must also match the filter.
    EquipQuality {
        cost: ManaCost,
        filter: ObjectFilter,
    },
    /// "Equip planeswalker [cost]" (rule 702.6e): "[Cost]: Attach this
    /// permanent to target planeswalker you control as though that
    /// planeswalker were a creature. Activate only as a sorcery."
    EquipPlaneswalker(ManaCost),
    /// "Equip [cost]. This ability costs {1} less to activate for each
    /// [amount]" (rules 702.6a, 602.2b / 601.2f: the total cost is
    /// determined after targets are chosen, 118.7a: a reduction applies to
    /// the generic part): `less` is computed with the chosen creature as
    /// target 0.
    EquipCostsLess {
        cost: ManaCost,
        less: Amount,
    },
    /// Casualty N (rule 702.153a): "As an additional cost to cast this
    /// spell, you may sacrifice a creature with power N or greater" (named
    /// in the payment, `AdditionalCost::Casualty`) and "When you cast this
    /// spell, if a casualty cost was paid for it, copy it"
    /// (`mechanics::casualty`).
    Casualty(u32),
    /// Casualty X (rules 702.153a, 107.3a: X is chosen as the spell is
    /// cast, the action's X, and the creature sacrificed has power X or
    /// greater), whose copy has the exceptions `except` (707.9b: "the copy
    /// isn't legendary") and, with `starting_loyalty_x`, starting loyalty X
    /// (306.5b). Written with `Ability::casualty_x` (`mechanics::casualty`).
    CasualtyX {
        except: CopyExceptions,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        starting_loyalty_x: bool,
    },
    /// Teamwork N (rule 702.194a): "As an additional cost to cast this
    /// spell, you may tap any number of creatures you control with total
    /// power N or more" (`AdditionalCost::Teamwork`); whether it was cast
    /// using teamwork is `Condition::CastUsingTeamwork` (`mechanics::teamwork`).
    Teamwork(u32),
    /// Station (rule 702.184a): "Tap another untapped creature you control:
    /// Put a number of charge counters on this permanent equal to the
    /// tapped creature's power. Activate only as a sorcery." A keyword that
    /// is an activated ability; it makes the card a station card (702.184b,
    /// 722; `mechanics::station`).
    Station,
    /// Reconfigure [cost] (rule 702.151a), which represents two activated
    /// abilities: "[Cost]: Attach this permanent to another target creature
    /// you control. Activate only as a sorcery" (`unattach: false`) and
    /// "[Cost]: Unattach this permanent. Activate only if this permanent is
    /// attached to a creature and only as a sorcery" (`unattach: true`). A
    /// card has both, added by `CardDefinition::with_reconfigure`; while
    /// attached it isn't a creature (702.151b; `mechanics::reconfigure`).
    /// `other`: the parts of its cost that aren't mana
    /// ("Reconfigure—Pay {2} or {E}{E}{E}", `with_reconfigure_costs`).
    Reconfigure {
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        other: Vec<Cost>,
        unattach: bool,
    },
    /// Embalm [cost] (rule 702.128a): "[Cost], Exile this card from your
    /// graveyard: Create a token that's a copy of this card, except it's
    /// white, it has no mana cost, and it's a Zombie in addition to its
    /// other types. Activate only as a sorcery." A keyword that is an
    /// activated ability (`mechanics::embalm`).
    Embalm(KeywordCost),
    /// Eternalize [cost] (rule 702.129a): "[Cost], Exile this card from
    /// your graveyard: Create a token that's a copy of this card, except
    /// it's black, it's 4/4, it has no mana cost, and it's a Zombie in
    /// addition to its other types. Activate only as a sorcery." A keyword
    /// that is an activated ability (`mechanics::eternalize`). `other`: the
    /// parts of its cost that aren't mana ("Eternalize—{2}{W}{W}, Discard
    /// a card"), with `text` its printed cost.
    Eternalize {
        cost: KeywordCost,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        other: Vec<Cost>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// Encore [cost] (rule 702.141a): "[Cost], Exile this card from your
    /// graveyard: For each opponent, create a token that's a copy of this
    /// card that attacks that opponent this turn if able. The tokens gain
    /// haste. Sacrifice them at the beginning of the next end step. Activate
    /// only as a sorcery" (`mechanics::encore`).
    Encore(KeywordCost),
    /// Unearth [cost] (rule 702.84a): "[Cost]: Return this card from your
    /// graveyard to the battlefield. It gains haste. Exile it at the
    /// beginning of the next end step. If it would leave the battlefield,
    /// exile it instead of putting it anywhere else. Activate only as a
    /// sorcery." A keyword that is an activated ability
    /// (`mechanics::unearth`).
    Unearth(KeywordCost),
    /// "Unearth—[costs]" (rule 702.84a) with a cost that isn't only mana
    /// ("Unearth—Pay eight {E}").
    UnearthWith(Vec<Cost>),
    /// Scavenge [cost] (rule 702.97a): "[Cost], Exile this card from your
    /// graveyard: Put a number of +1/+1 counters equal to the power of the
    /// card you exiled on target creature. Activate only as a sorcery." A
    /// keyword that is an activated ability (`mechanics::scavenge`).
    Scavenge(KeywordCost),
    /// Craft with [materials] [cost] (rule 702.167a): "[Cost], Exile this
    /// permanent, Exile [materials] from among permanents you control
    /// and/or cards in your graveyard: Return this card to the battlefield
    /// transformed under its owner's control. Activate only as a sorcery."
    /// A keyword that is an activated ability (`mechanics::craft`).
    Craft(Box<crate::mechanics::craft::Craft>),
    /// Conspire (rule 702.78a): "As an additional cost to cast this spell,
    /// you may tap two untapped creatures you control that each share a
    /// color with it" (named in the payment, `AdditionalCost::Conspire`) and
    /// "When you cast this spell, if its conspire cost was paid, copy it"
    /// (`mechanics::conspire`).
    Conspire,
    /// "Equip—[costs]" (rule 702.6a) with a cost that isn't only mana
    /// ("Equip—Sacrifice another nonland permanent"): the activated ability
    /// it stands for, built by `Ability::equip_with` (`mechanics::equip`).
    EquipWith(ActivatedAbility),
    /// Cycling [cost] (rule 702.29a): "[Cost], Discard this card: Draw a
    /// card", activated only from the hand. With `typecycling` (702.29e),
    /// "[Type]cycling [cost]": search the library for a card of that
    /// subtype instead, reveal it, put it into your hand, then shuffle.
    Cycling {
        cost: ManaCost,
        typecycling: Option<String>,
        /// Rule 702.29a: the parts of a cycling cost that aren't mana
        /// ("Cycling—Pay 2 life", "Cycling—Sacrifice a land"), paid with
        /// the mana.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        other: Vec<Cost>,
        /// The keyword as printed when its cost isn't only mana
        /// ("Cycling—Pay 2 life.").
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// Sneak [cost] (rule 702.190a): during your declare blockers step, it
    /// may be cast for this cost by also returning an unblocked attacker
    /// you control to its owner's hand (`AlternativeCost::Sneak`,
    /// `AdditionalCost::Return`); a permanent spell cast this way enters
    /// tapped and attacking (702.190b; `mechanics::sneak`).
    Sneak(ManaCost),
    /// "As an additional cost to cast this spell, you may [cost]" (rule
    /// 118.8b: an optional additional cost), paid when the payment says so
    /// (`AdditionalCost::OptionalCost`); "if this spell's additional cost
    /// was paid" is `Condition::AdditionalCostPaid`.
    OptionalAdditionalCost(Cost),
    /// Web-slinging [cost] (rule 702.188a): it may be cast for this cost by
    /// also returning a tapped creature you control to its owner's hand
    /// (`AlternativeCost::WebSlinging`, `AdditionalCost::Return`;
    /// `mechanics::web_slinging`).
    WebSlinging(ManaCost),
    /// Gift [a something] (rule 702.174a): as it's cast, its controller may
    /// promise the gift to an opponent (`AdditionalCost::Gift`); an
    /// instant's or sorcery's `effect` (the gift, for
    /// `PlayerRef::GiftRecipient`) then happens before its other
    /// instructions (702.174j). A permanent's is a triggered ability
    /// (`CardDefinition::gift`, `mechanics::gift`).
    Gift {
        gift: crate::mechanics::gift::Gift,
        effect: Box<Effect>,
    },
    /// Evoke [cost] (rule 702.74a): it may be cast for this cost
    /// (`AlternativeCost::Evoke`); its "when this permanent enters, if its
    /// evoke cost was paid, its controller sacrifices it" is a triggered
    /// ability `CardDefinition::evoke` / `evoke_with` adds with it
    /// (`mechanics::evoke`). (States saved when the cost was mana alone
    /// have the `ManaCost` here; it still loads.)
    Evoke(#[serde(deserialize_with = "crate::mechanics::evoke::cost_or_saved_mana")] EvokeCost),
    /// Escalate [cost] (rule 702.120a): for each mode chosen beyond the
    /// first, these costs are paid in addition (`mechanics::escalate`).
    Escalate(Vec<Cost>),
    /// Emerge [cost] (rule 702.119a), or "emerge from [quality]" (702.119b):
    /// it may be cast for this cost (`AlternativeCost::Emerge`) by also
    /// sacrificing a permanent matching `sacrifice` (a creature, for plain
    /// emerge; `AdditionalCost::Emerge`), the total cost reduced by generic
    /// mana equal to its mana value (`mechanics::emerge`). The cost may be
    /// "equal to its mana cost" (granted, `KeywordCost::ItsManaCost`).
    Emerge {
        #[serde(deserialize_with = "keyword_cost_or_mana")]
        cost: KeywordCost,
        sacrifice: crate::target::ObjectFilter,
    },
    /// Ninjutsu [cost] (rule 702.49a): an activated ability that functions
    /// only from the hand (`mechanics::ninjutsu`).
    Ninjutsu(ManaCost),
    /// Commander ninjutsu [cost] (rule 702.49d): ninjutsu that functions
    /// while the card is in the command zone too (`mechanics::ninjutsu`).
    CommanderNinjutsu(ManaCost),
    /// Impending N—[cost] (rule 702.176a): it may be cast for this cost
    /// (`AlternativeCost::Impending`); the abilities the keyword also
    /// represents (enters with N time counters, isn't a creature while it
    /// has one, removes one each end step) are added with it by
    /// `CardDefinition::impending` (`mechanics::impending`).
    Impending {
        count: u32,
        cost: ManaCost,
    },
    /// Bestow [cost] (rule 702.103a): it may be cast bestowed for this cost
    /// (`AlternativeCost::Bestow`), as an Aura spell with enchant creature
    /// (`mechanics::bestow`); `additional`: the parts of that cost that
    /// aren't mana ("Bestow—{R}, Collect evidence 6"), paid with it. (Saved
    /// before it had them, it was the mana cost alone.)
    #[serde(deserialize_with = "bestow_or_mana")]
    Bestow {
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        additional: Vec<Cost>,
    },
    /// Mutate [cost] (rule 702.140a): the card may be cast for this cost
    /// (`AlternativeCost::Mutate`), as a mutating creature spell that merges
    /// with its target (`mechanics::mutate`).
    Mutate(ManaCost),
    /// Morph [cost] (rule 702.37a) or, with `mega`, megamorph [cost]
    /// (702.37b): the card may be cast face down for {3}
    /// (`AlternativeCost::Morph`, 702.37c), and the face-down permanent
    /// turned face up for this cost (702.37e, `GameAction::TurnFaceUp`);
    /// megamorph puts a +1/+1 counter on it as it is
    /// (`mechanics::face_down`, `mechanics::morph`).
    Morph {
        cost: ManaCost,
        mega: bool,
        /// "Morph—Reveal a [filter] card in your hand" (rules 702.37a,
        /// 701.20a): the morph cost (beside `cost`'s mana) is revealing a
        /// matching card from its controller's hand, named in the face-up
        /// payment (`AdditionalCost::Reveal`); the card stays in hand.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reveal: Option<ObjectFilter>,
        /// "Morph—[non-mana costs]" (rules 702.37a, 118.3: "Discard a
        /// card", "Return two Islands you control to their owner's hand"):
        /// paid beside `cost`'s mana, each part named in the face-up
        /// payment's `additional` as for an activated ability's costs.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        costs: Vec<Cost>,
    },
    /// Disguise [cost] (rule 702.168a): the card may be cast face down for
    /// {3} as a 2/2 with ward {2} (`AlternativeCost::Disguise`, 702.168b),
    /// and turned face up for this cost (702.168d, `mechanics::disguise`).
    Disguise(ManaCost),
    /// "Disguise [cost]. This cost is reduced by {1} for each [amount]"
    /// (rules 702.168a, 702.168d, 118.7a: the reduction takes generic mana
    /// only): a disguise ability whose cost is `cost` less `less` generic
    /// mana, `less` computed for the permanent's controller with it as
    /// "this" as the special action is taken.
    DisguiseCostsLess {
        cost: ManaCost,
        less: Amount,
    },
    /// Toxic N (rule 702.164a): a static ability; several instances add
    /// up to the creature's total toxic value (702.164b), which its combat
    /// damage to a player gives as poison counters (702.164c;
    /// `mechanics::toxic`).
    Toxic(u32),
    /// Landwalk keyed by a land filter (rules 702.14a, 702.14c): "nonbasic
    /// landwalk", "snow landwalk", "legendary landwalk": the creature can't
    /// be blocked as long as the defending player controls at least one
    /// land matching the filter (judged with the defending player as
    /// "you"). The five basic landwalks stay `Keyword`s
    /// (`Keyword::landwalk_type`). Built with `Ability::landwalk`
    /// (`mechanics::landwalk`).
    Landwalk(ObjectFilter),
    /// "Bands with other [quality]" (rule 702.22b), a special form of
    /// banding: "bands with other legendary creatures". Built with
    /// `Ability::bands_with_other` (`mechanics::banding`).
    BandsWithOther(ObjectFilter),
}

/// `TriggersAdditionalTime::cause`, or the `entering` flag it replaced (in
/// saved states): `true` is "a permanent entering the battlefield".
#[derive(Deserialize)]
#[serde(untagged)]
enum CauseOrEntering {
    Entering(bool),
    Cause(Option<EventFilter>),
}

fn cause_or_entering<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<EventFilter>, D::Error> {
    Ok(match CauseOrEntering::deserialize(d)? {
        CauseOrEntering::Entering(true) => Some(EventFilter::enters(ObjectFilter::permanent())),
        CauseOrEntering::Entering(false) => None,
        CauseOrEntering::Cause(cause) => cause,
    })
}

/// Which activated abilities an effect on "activated abilities" covers, by
/// their kind: whether they're mana abilities (rule 605.1a) or loyalty
/// abilities (606.3).
#[derive(
    Copy,
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum WhichAbilities {
    /// Every activated ability, mana abilities included.
    #[default]
    Included,
    /// "Unless they're mana abilities", "abilities that aren't mana
    /// abilities": only abilities that aren't.
    Excluded,
    /// "Mana abilities of [this]": only mana abilities.
    Only,
    /// "Loyalty abilities of [planeswalkers]" (rule 606.3: an ability with
    /// a loyalty symbol in its cost).
    Loyalty,
    /// "Abilities that aren't mana abilities or loyalty abilities" (rules
    /// 605.1a, 606.3).
    NeitherManaNorLoyalty,
    /// "Power-up abilities" (rule 702.193a).
    PowerUp,
    /// Cycling abilities, typecycling included ("players can't cycle
    /// cards", rules 702.29a, 702.29e-f).
    Cycling,
}

impl WhichAbilities {
    pub fn is_included(&self) -> bool {
        *self == WhichAbilities::Included
    }

    /// Whether `ability` is covered.
    pub fn covers(self, ability: &ActivatedAbility) -> bool {
        match self {
            WhichAbilities::Included => true,
            WhichAbilities::Excluded => !ability.mana_ability,
            WhichAbilities::Only => ability.mana_ability,
            WhichAbilities::Loyalty => ability.is_loyalty(),
            WhichAbilities::PowerUp => ability.power_up,
            WhichAbilities::Cycling => ability.cycling,
            WhichAbilities::NeitherManaNorLoyalty => {
                !ability.mana_ability && !WhichAbilities::Loyalty.covers(ability)
            }
        }
    }
}

impl StaticAbility {
    /// "You may have [filter creatures] assign [their] combat damage as
    /// though [they] weren't blocked" (an exception to rule 510.1c),
    /// chosen for each creature as it assigns damage.
    pub fn as_though_unblocked(filter: ObjectFilter) -> Self {
        StaticAbility::AssignCombatDamageAsThoughUnblocked {
            filter,
            forced: false,
        }
    }
    /// The same with the choice already made: every blocked matching
    /// attacker assigns its combat damage as though it weren't blocked.
    pub fn as_though_unblocked_forced(filter: ObjectFilter) -> Self {
        StaticAbility::AssignCombatDamageAsThoughUnblocked {
            filter,
            forced: true,
        }
    }
    /// "As this enters or is turned face up, ..." (rule 708.11): this
    /// as-enters choice (`AsEntersBecomes`, `EntersAsCopy`) also applies as
    /// the permanent is turned face up.
    pub fn or_as_turned_face_up(self) -> Self {
        StaticAbility::AlsoAsTurnedFaceUp(Box::new(self))
    }
    /// The as-enters ability itself, whether or not it also applies as the
    /// permanent is turned face up (`AlsoAsTurnedFaceUp`).
    pub fn as_enters(&self) -> &StaticAbility {
        match self {
            StaticAbility::AlsoAsTurnedFaceUp(inner) => inner,
            other => other,
        }
    }
    /// "If this card is in your opening hand, you may begin the game with
    /// it on the battlefield" (rule 103.6a).
    pub fn may_begin_game_on_battlefield() -> Self {
        StaticAbility::MayBeginGameOnBattlefield {
            not_starting_player: false,
            counters: vec![],
            exile_from_hand: 0,
        }
    }
    /// "... and you're not the starting player" (rules 103.1, 103.6a), on
    /// `MayBeginGameOnBattlefield`.
    pub fn if_not_starting_player(mut self) -> Self {
        if let StaticAbility::MayBeginGameOnBattlefield {
            not_starting_player,
            ..
        } = &mut self
        {
            *not_starting_player = true;
        }
        self
    }
    /// "... on the battlefield with [N counters] on it" (rule 103.6a), on
    /// `MayBeginGameOnBattlefield`.
    pub fn beginning_with_counters(mut self, counter: CounterKind, count: u32) -> Self {
        if let StaticAbility::MayBeginGameOnBattlefield { counters, .. } = &mut self {
            counters.push((counter, count));
        }
        self
    }
    /// "If you do, exile [N] card(s) from your hand" (rule 103.6a), on
    /// `MayBeginGameOnBattlefield`.
    pub fn then_exile_from_hand(mut self, count: u32) -> Self {
        if let StaticAbility::MayBeginGameOnBattlefield {
            exile_from_hand, ..
        } = &mut self
        {
            *exile_from_hand = count;
        }
        self
    }
    /// "You may reveal this card from your opening hand. If you do, at the
    /// beginning of the first upkeep, [effect]" (rule 103.6b).
    pub fn may_reveal_from_opening_hand(effect: Effect) -> Self {
        Self::may_reveal_from_opening_hand_at(crate::state::DelayedAt::NextUpkeep, effect)
    }
    /// "You may reveal this card from your opening hand. If you do, [when
    /// / at the beginning of ...], [effect]" (rules 103.6b, 603.7): a
    /// delayed triggered ability created as it's revealed.
    pub fn may_reveal_from_opening_hand_at(at: crate::state::DelayedAt, effect: Effect) -> Self {
        StaticAbility::MayRevealFromOpeningHand {
            effect: Box::new(effect),
            at,
        }
    }
    /// "You may look at an additional N cards each time you surveil"
    /// (rule 701.25a).
    pub fn surveil_looks_at_additional(count: u32) -> Self {
        StaticAbility::SurveilLooksAtAdditional { count }
    }
    /// "Activated abilities of [sources] cost [mana] more to activate"
    /// (rules 602.2b / 601.2f), mana abilities included; narrowed with
    /// `.unless_mana_abilities()` / `.mana_abilities_only()`, a life
    /// payment added with `.plus_life(n)`.
    /// "Activated abilities of [sources] can't be activated" (rules 602.5,
    /// 101.2), mana abilities included, for every player.
    pub fn cant_be_activated(sources: ObjectFilter) -> StaticAbility {
        StaticAbility::Restriction {
            filter: sources,
            restriction: Restriction::abilities_cant_be_activated(),
        }
    }
    /// "[Who] can't activate ..." (relative to this ability's controller)
    /// on `cant_be_activated`.
    pub fn only_by(self, who: Who) -> StaticAbility {
        self.cant_activate(|_, activators, _| *activators = who)
    }
    /// "... with {T} in their activation costs" (107.5) on
    /// `cant_be_activated`.
    pub fn only_tap_abilities(self) -> StaticAbility {
        self.cant_activate(|tap_cost_only, _, _| *tap_cost_only = true)
    }
    /// "... unless they're mana abilities" (605.1a) on `cant_be_activated`.
    pub fn except_mana_abilities(self) -> StaticAbility {
        self.cant_activate(|_, _, abilities| *abilities = WhichAbilities::Excluded)
    }
    /// "... loyalty abilities" (606.3) on `cant_be_activated`.
    pub fn only_loyalty_abilities(self) -> StaticAbility {
        self.cant_activate(|_, _, abilities| *abilities = WhichAbilities::Loyalty)
    }
    /// "... abilities that aren't mana abilities or loyalty abilities"
    /// (605.1a, 606.3) on `cant_be_activated`.
    pub fn except_mana_and_loyalty_abilities(self) -> StaticAbility {
        self.cant_activate(|_, _, abilities| *abilities = WhichAbilities::NeitherManaNorLoyalty)
    }
    /// "Power-up abilities" (702.193a) on `cant_be_activated`.
    pub fn only_power_up_abilities(self) -> StaticAbility {
        self.cant_activate(|_, _, abilities| *abilities = WhichAbilities::PowerUp)
    }
    /// "Players can't cycle cards" (702.29a) on `cant_be_activated`: only
    /// cycling abilities, typecycling included (702.29e-f).
    pub fn only_cycling_abilities(self) -> StaticAbility {
        self.cant_activate(|_, _, abilities| *abilities = WhichAbilities::Cycling)
    }
    /// Refines `cant_be_activated`; anything else is returned unchanged.
    fn cant_activate(
        mut self,
        refine: impl FnOnce(&mut bool, &mut Who, &mut WhichAbilities),
    ) -> StaticAbility {
        if let StaticAbility::Restriction {
            restriction:
                Restriction::AbilitiesCantBeActivated {
                    tap_cost_only,
                    activators,
                    abilities,
                },
            ..
        } = &mut self
        {
            refine(tap_cost_only, activators, abilities);
        }
        self
    }
    /// "You control [players]" (rule 724; `StaticAbility::Controlled`).
    pub fn controls_player(players: crate::target::ControllerFilter) -> StaticAbility {
        StaticAbility::ForPlayers {
            players,
            ability: Box::new(StaticAbility::Controlled),
        }
    }
    /// "Spells and abilities your opponents control can't cause you to
    /// [discard cards / sacrifice permanents]" (rule 101.2).
    pub fn opponents_cant_cause_you_to(discard: bool, sacrifice: bool) -> StaticAbility {
        StaticAbility::CantCauseYouTo {
            causes: Causes::OpponentsSpellsAndAbilities,
            discard,
            sacrifice,
            exile: false,
            objects: None,
        }
    }
    /// "[Players] can't play lands" (rules 305.1, 101.2).
    pub fn cant_play_lands(players: Who) -> StaticAbility {
        StaticAbility::CantPlayLands {
            players,
            from: None,
            lands: None,
        }
    }
    /// "[Players] can't play [filter] lands" ("lands with the chosen name
    /// can't be played"; rules 305.1, 101.2, 201.4).
    pub fn cant_play_lands_matching(players: Who, lands: ObjectFilter) -> StaticAbility {
        StaticAbility::CantPlayLands {
            players,
            from: None,
            lands: Some(lands),
        }
    }
    /// "[Players] must attack [defenders] or a planeswalker [they] control
    /// with at least one creature each combat if able" (rule 508.1d).
    pub fn must_attack_with_at_least_one(players: Who, defenders: Who) -> StaticAbility {
        StaticAbility::AttackWithAtLeastOneIfAble {
            players,
            defenders,
            planeswalkers: true,
            battles: false,
        }
    }
    /// "[Players] must attack with at least one creature each combat if
    /// able" (rule 508.1d), whatever it attacks: a player, a planeswalker or
    /// a battle (508.1b).
    pub fn must_attack_with_at_least_one_creature(players: Who) -> StaticAbility {
        StaticAbility::AttackWithAtLeastOneIfAble {
            players,
            defenders: Who::Any,
            planeswalkers: true,
            battles: true,
        }
    }
    /// "[Players] can't gain life" (rule 119.7).
    pub fn cant_gain_life(who: Who) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::life_gained(who)])
    }
    /// "[Player's] life total can't change" (rules 119.7-119.8): no life is
    /// gained, lost or paid.
    pub fn life_total_cant_change(who: Who) -> StaticAbility {
        StaticAbility::Cant(vec![
            ProposedEvent::life_gained(who),
            ProposedEvent::life_lost(who),
        ])
    }
    /// "Damage doesn't cause [player] to lose life" (rule 120.3a).
    pub fn damage_costs_no_life(who: Who) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::LifeLost {
            who,
            from_damage: true,
        }])
    }
    /// "[Players] can't get [kind] counters" (rules 122.1, 122.1f); `None`:
    /// counters of any kind.
    pub fn cant_get_counters(who: Who, counter: Option<CounterKind>) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::counters_put_on_players(
            counter,
            Who::Any,
            who,
        )])
    }
    /// "[Filter] can't have [kind] counters put on [it]" (rules 113.6i,
    /// 122.6): the object's own such ability also works as it enters.
    pub fn cant_have_counters(on: ObjectFilter, counter: Option<CounterKind>) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::counters_put(on, counter, Who::Any)])
    }
    /// "[Kind] counters can't be removed from [filter]" (rules 122.1,
    /// 101.2): a cost that removes them can't be paid, and a permanent that
    /// keeps its stun counters doesn't untap (122.1d).
    pub fn cant_lose_counters(from: ObjectFilter, counter: Option<CounterKind>) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::CountersRemoved { from, counter }])
    }
    /// "[Players] can't draw cards" (rule 121.2b).
    pub fn cant_draw(who: Who) -> StaticAbility {
        StaticAbility::cant_draw_more_than(who, 0)
    }
    /// "[Players] can't draw more than N cards each turn" (rule 121.2b).
    pub fn cant_draw_more_than(who: Who, n: u32) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::Draw {
            who,
            condition: None,
            already_drawn: n,
        }])
    }
    /// "[Players] can't lose the game" (rule 101.1: it beats the rules and
    /// effects that would make them lose, 104.3); an opponent's "you win the
    /// game" (104.2b) still ends it.
    pub fn cant_lose(who: Who) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::LoseGame { who }])
    }
    /// "[Players] can't win the game" (rules 101.1, 104.2b): an effect
    /// stating that they win does nothing.
    pub fn cant_win(who: Who) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::WinGame { who }])
    }
    /// "You can't lose the game and your opponents can't win the game".
    pub fn cant_lose_nor_opponents_win() -> StaticAbility {
        StaticAbility::Cant(vec![
            ProposedEvent::LoseGame { who: Who::You },
            ProposedEvent::WinGame { who: Who::Opponent },
        ])
    }
    /// "[Filter] can't enter the battlefield" (rule 614.17d): a filter of
    /// permanents ("lands") is about what it would be there, any other
    /// ("creature cards in graveyards") about the card where it is.
    pub fn cant_enter_battlefield(what: ObjectFilter) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::Enters { what }])
    }
    /// "[Filter] spells can't be countered" (rule 101.2): of a permanent,
    /// or the spell's own (604.5, `ObjectFilter::spell().this()`).
    pub fn cant_be_countered(spells: ObjectFilter) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::SpellCountered {
            by: Who::Any,
            what: spells,
            by_spell: None,
        }])
    }
    /// "[Filter] spells can't be countered by [`by`] spells" (rule 101.2).
    pub fn cant_be_countered_by(spells: ObjectFilter, by: ObjectFilter) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::SpellCountered {
            by: Who::Any,
            what: spells,
            by_spell: Some(by),
        }])
    }
    /// "Abilities can't be countered" (rules 101.2, 701.6a).
    pub fn abilities_cant_be_countered() -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::AbilityCountered])
    }
    /// "[Players] can't search libraries" (rules 701.23, 101.2): no library,
    /// whoever's it is and whatever controls the effect; "then shuffle"
    /// still happens, but "you may search" can't be chosen.
    pub fn cant_search_libraries(who: Who) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::SearchLibrary {
            who,
            own_effect: false,
        }])
    }
    /// "[Players] can't search libraries. Any player may pay [cost] for
    /// that player to ignore this effect until end of turn" (rules 701.23,
    /// 116.2d).
    pub fn cant_search_libraries_unless_paid(
        who: Who,
        cost: crate::mana::ManaCost,
    ) -> StaticAbility {
        StaticAbility::MayIgnore {
            ability: Box::new(StaticAbility::cant_search_libraries(who)),
            who: crate::effect::PlayerRef::EachPlayer,
            costs: vec![Cost::Mana(cost)],
        }
    }
    /// "Spells and abilities [players] control can't cause their controller
    /// to search their library" (rules 701.23, 101.2); they still shuffle
    /// when told to.
    pub fn cant_search_own_libraries(who: Who) -> StaticAbility {
        StaticAbility::Cant(vec![ProposedEvent::SearchLibrary {
            who,
            own_effect: true,
        }])
    }
    /// "Players can't cast spells from [zones matching the filter]" (rule
    /// 101.2).
    pub fn cant_cast_from(filter: ObjectFilter) -> StaticAbility {
        StaticAbility::cant_cast_from_by(Who::Any, filter)
    }
    /// "[Casters] can't cast spells from [zones matching the filter]".
    pub fn cant_cast_from_by(casters: Who, filter: ObjectFilter) -> StaticAbility {
        StaticAbility::CantCastFrom { filter, casters }
    }
    /// "[Players] can't play land cards from [zone]" (rules 305.1, 101.2).
    pub fn cant_play_lands_from(players: Who, zone: crate::target::FilterZone) -> StaticAbility {
        StaticAbility::CantPlayLands {
            players,
            from: Some(zone),
            lands: None,
        }
    }
    pub fn activation_cost_increase(sources: ObjectFilter, mana: &str) -> StaticAbility {
        StaticAbility::ActivationCostIncrease {
            sources,
            mana: ManaCost::parse(mana).expect("bad mana cost"),
            life: 0,
            costs: vec![],
            abilities: WhichAbilities::Included,
            targeting: None,
            activators: None,
            per_symbol: None,
        }
    }

    /// "... for each [color] mana symbol in their activation costs" (rules
    /// 107.4, 602.1a) on an `ActivationCostIncrease`, or "in their mana costs"
    /// on a `SpellCostsAlso`.
    pub fn for_each_symbol(mut self, color: crate::mana::Color) -> StaticAbility {
        if let StaticAbility::ActivationCostIncrease { per_symbol, .. }
        | StaticAbility::SpellCostsAlso { per_symbol, .. } = &mut self
        {
            *per_symbol = Some(color);
        }
        self
    }

    /// "... that target [filter]" (rule 601.2f, judged with the targets
    /// chosen) on an `ActivationCostIncrease` or `ActivationCostReduction`.
    pub fn that_target(mut self, filter: ObjectFilter) -> StaticAbility {
        if let StaticAbility::ActivationCostIncrease { targeting, .. }
        | StaticAbility::ActivationCostReduction { targeting, .. } = &mut self
        {
            *targeting = Some(filter);
        }
        self
    }

    /// "... unless they're mana abilities" (rule 605.1a) on an
    /// `ActivationCostIncrease`.
    pub fn unless_mana_abilities(mut self) -> StaticAbility {
        if let StaticAbility::ActivationCostIncrease { abilities, .. }
        | StaticAbility::ActivationCostReduction { abilities, .. } = &mut self
        {
            *abilities = WhichAbilities::Excluded;
        }
        self
    }

    /// "Loyalty abilities of [sources] cost ..." (rule 606.3) on an
    /// `ActivationCostIncrease` or `ActivationCostReduction`.
    pub fn loyalty_abilities_only(mut self) -> StaticAbility {
        if let StaticAbility::ActivationCostIncrease { abilities, .. }
        | StaticAbility::ActivationCostReduction { abilities, .. } = &mut self
        {
            *abilities = WhichAbilities::Loyalty;
        }
        self
    }

    /// "[Attackers] can't attack [players `defending` describes] unless
    /// their controller pays [cost] for each of them" (rules 508.1d,
    /// 508.1h): a `CostToAttack` attacking players only, with no other
    /// costs and no X; the modifiers below add those.
    pub fn cost_to_attack(
        attackers: ObjectFilter,
        defending: Who,
        cost: ManaCost,
    ) -> StaticAbility {
        StaticAbility::CostToAttack {
            attackers,
            defending,
            cost,
            planeswalkers: false,
            only_planeswalkers: false,
            other: vec![],
            x_is: None,
        }
    }

    /// "... attack planeswalkers you control" on a `CostToAttack`: attacking
    /// you is free (rule 508.1b: what each creature attacks is declared).
    pub fn only_planeswalkers(mut self) -> StaticAbility {
        if let StaticAbility::CostToAttack {
            only_planeswalkers, ..
        } = &mut self
        {
            *only_planeswalkers = true;
        }
        self
    }

    /// "... attack you or planeswalkers you control" on a `CostToAttack`.
    pub fn or_planeswalkers(mut self) -> StaticAbility {
        if let StaticAbility::CostToAttack { planeswalkers, .. } = &mut self {
            *planeswalkers = true;
        }
        self
    }

    /// "[Blockers] can't block unless their controller pays [cost] for each
    /// of them" (rules 509.1c-d): a `CostToBlock` whatever they block, with
    /// no other costs and no X; the modifiers below add those.
    pub fn cost_to_block(blockers: ObjectFilter, cost: ManaCost) -> StaticAbility {
        StaticAbility::CostToBlock {
            blockers,
            cost,
            attackers: None,
            other: vec![],
            x_is: None,
        }
    }

    /// "... can't block [filter creatures] unless ... for each of those
    /// creatures" on a `CostToBlock`.
    pub fn blocking(mut self, filter: ObjectFilter) -> StaticAbility {
        if let StaticAbility::CostToBlock { attackers, .. } = &mut self {
            *attackers = Some(filter);
        }
        self
    }

    /// Costs other than mana ("unless you sacrifice two Islands", rules
    /// 508.1h, 509.1d) on a `CostToAttack` or `CostToBlock`.
    pub fn with_other_costs(mut self, costs: Vec<Cost>) -> StaticAbility {
        if let StaticAbility::CostToAttack { other, .. }
        | StaticAbility::CostToBlock { other, .. } = &mut self
        {
            *other = costs;
        }
        self
    }

    /// "... where X is [amount]" (rule 107.3c) on a `CostToAttack` or
    /// `CostToBlock` whose cost has an X. Given to a player by a resolving
    /// ability ("creatures can't attack this turn unless ... {X}"), the
    /// amount is fixed as it resolves (608.2h; `Amount::X`: the X announced).
    pub fn with_x_is(mut self, amount: Amount) -> StaticAbility {
        if let StaticAbility::CostToAttack { x_is, .. } | StaticAbility::CostToBlock { x_is, .. } =
            &mut self
        {
            *x_is = Some(amount);
        }
        self
    }

    /// "Abilities [who] activate ... cost {N} less / more" (rule 602.2) on
    /// an `ActivationCostReduction` or `ActivationCostIncrease`.
    pub fn activated_by(mut self, who: Who) -> StaticAbility {
        if let StaticAbility::ActivationCostReduction { activators, .. }
        | StaticAbility::ActivationCostIncrease { activators, .. } = &mut self
        {
            *activators = Some(who);
        }
        self
    }

    /// "Mana abilities of [sources] cost ..." (rule 605.1a) on an
    /// `ActivationCostIncrease`.
    pub fn mana_abilities_only(mut self) -> StaticAbility {
        if let StaticAbility::ActivationCostIncrease { abilities, .. } = &mut self {
            *abilities = WhichAbilities::Only;
        }
        self
    }

    /// "... cost an additional [costs] to activate" (rules 118.8, 602.2b)
    /// on an `ActivationCostIncrease`.
    pub fn plus_costs(mut self, more: Vec<Cost>) -> StaticAbility {
        if let StaticAbility::ActivationCostIncrease { costs, .. } = &mut self {
            *costs = more;
        }
        self
    }

    /// "... cost an additional N life to activate" (rules 602.2b, 119.4)
    /// on an `ActivationCostIncrease`.
    pub fn plus_life(mut self, n: u32) -> StaticAbility {
        if let StaticAbility::ActivationCostIncrease { life, .. } = &mut self {
            *life = n;
        }
        self
    }
}

impl StaticAbility {
    /// "You may play [filter cards]" (rules 601.3, 305.1): lands and spells
    /// alike, paying their costs, with no condition or extra cost; the
    /// other `MayPlay` options are off.
    pub fn may_play(filter: ObjectFilter) -> StaticAbility {
        StaticAbility::MayPlay {
            filter,
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
            exiled_instead_of_graveyard: false,
        }
    }

    /// "You may play [that card] without paying its mana cost" (rules
    /// 118.9, 305.1): `may_play`, for free.
    pub fn may_play_free(filter: ObjectFilter) -> StaticAbility {
        let mut ability = StaticAbility::may_play(filter);
        if let StaticAbility::MayPlay { free, .. } = &mut ability {
            *free = true;
        }
        ability
    }

    /// "[Spells] [casters] cast may be cast without paying their mana
    /// costs" (rule 118.9).
    pub fn cast_without_paying_mana_cost(spells: ObjectFilter, casters: Who) -> StaticAbility {
        StaticAbility::CastWithoutPayingManaCost {
            spells,
            casters,
            as_though_flash: false,
        }
    }

    /// "[Casters] may cast [spells] without paying their mana costs and as
    /// though they had flash" (rules 118.9, 601.3c: the flash only for a
    /// spell cast without paying its mana cost).
    pub fn cast_without_paying_mana_cost_as_though_flash(
        spells: ObjectFilter,
        casters: Who,
    ) -> StaticAbility {
        StaticAbility::CastWithoutPayingManaCost {
            spells,
            casters,
            as_though_flash: true,
        }
    }

    /// "[This] has all activated [and triggered] abilities of [from]"
    /// (rule 613.1f, `StaticAbility::HasAbilitiesOf`).
    pub fn has_abilities_of(from: ObjectFilter, triggered: bool) -> StaticAbility {
        StaticAbility::HasAbilitiesOf {
            from,
            activated: true,
            triggered,
            protection: false,
            once_each_turn: false,
            landwalk: false,
            to: None,
            loyalty_only: false,
            keywords: vec![],
            except_loyalty: false,
            except_mana: false,
            any_color_mana: false,
        }
    }

    /// "[This] has all activated abilities of [from] except for loyalty
    /// abilities. You may spend mana as though it were mana of any color to
    /// activate those abilities" (rules 613.1f, 606.2, 609.4b).
    pub fn has_nonloyalty_abilities_of_with_any_color(from: ObjectFilter) -> StaticAbility {
        let mut this = Self::has_abilities_of(from, false);
        if let StaticAbility::HasAbilitiesOf {
            except_loyalty,
            any_color_mana,
            ..
        } = &mut this
        {
            *except_loyalty = true;
            *any_color_mana = true;
        }
        this
    }

    /// "[This] has all loyalty abilities of [from]" (rules 613.1f, 606.2).
    pub fn has_loyalty_abilities_of(from: ObjectFilter) -> StaticAbility {
        StaticAbility::HasAbilitiesOf {
            from,
            activated: true,
            triggered: false,
            protection: false,
            once_each_turn: false,
            landwalk: false,
            to: None,
            loyalty_only: true,
            keywords: vec![],
            except_loyalty: false,
            except_mana: false,
            any_color_mana: false,
        }
    }

    /// "[This] has each protection ability of [from]" (rules 613.1f,
    /// 702.16).
    pub fn has_protection_abilities_of(from: ObjectFilter) -> StaticAbility {
        StaticAbility::HasAbilitiesOf {
            from,
            activated: false,
            triggered: false,
            protection: true,
            once_each_turn: false,
            landwalk: false,
            to: None,
            loyalty_only: false,
            keywords: vec![],
            except_loyalty: false,
            except_mana: false,
            any_color_mana: false,
        }
    }

    /// "The same is true for ... landwalk [and] protection" of a
    /// `has_keyword_abilities_of` (rules 702.1c, 702.14c, 702.16a: every
    /// ability of either kind).
    pub fn and_landwalk_and_protection(mut self) -> StaticAbility {
        if let StaticAbility::HasAbilitiesOf {
            landwalk,
            protection,
            ..
        } = &mut self
        {
            *landwalk = true;
            *protection = true;
        }
        self
    }
    /// "[This] has each [keyword] ability of [from]", variants included
    /// (rules 613.1f, 702.1, 702.11d).
    pub fn has_keyword_abilities_of(from: ObjectFilter, keywords: &[Keyword]) -> StaticAbility {
        StaticAbility::HasAbilitiesOf {
            from,
            activated: false,
            triggered: false,
            protection: false,
            once_each_turn: false,
            landwalk: false,
            to: None,
            loyalty_only: false,
            keywords: keywords.to_vec(),
            except_loyalty: false,
            except_mana: false,
            any_color_mana: false,
        }
    }

    /// "[This] has all activated abilities of [from] except mana abilities"
    /// (rules 613.1f, 605.1a).
    pub fn has_nonmana_abilities_of(from: ObjectFilter) -> StaticAbility {
        let mut this = Self::has_abilities_of(from, false);
        if let StaticAbility::HasAbilitiesOf { except_mana, .. } = &mut this {
            *except_mana = true;
        }
        this
    }

    /// "Mana of any type can be spent to activate [filter]'s abilities"
    /// (rule 609.4b).
    pub fn any_type_of_mana_for_abilities_of(filter: ObjectFilter) -> StaticAbility {
        StaticAbility::SpendAsThoughAnyColor {
            mana: None,
            abilities_of: filter,
            any_type: true,
        }
    }

    /// "You may activate each of those abilities only once each turn"
    /// (rule 602.5b) on a `HasAbilitiesOf`.
    pub fn activated_only_once_each_turn(self) -> StaticAbility {
        let mut this = self;
        if let StaticAbility::HasAbilitiesOf { once_each_turn, .. } = &mut this {
            *once_each_turn = true;
        }
        this
    }
}

impl StaticAbility {
    /// "Players can't pay life [or sacrifice `sacrifice`] to cast spells or
    /// activate abilities [that aren't mana abilities]" (rules 101.2, 118.3,
    /// 119.4b; see `PlayersCantPayForCosts`).
    pub fn players_cant_pay_for_costs(
        life: bool,
        sacrifice: Option<ObjectFilter>,
        mana_abilities: bool,
    ) -> StaticAbility {
        StaticAbility::PlayersCantPayForCosts {
            life,
            sacrifice,
            mana_abilities,
        }
    }

    /// "You may spend [mana / `mana` mana] as though it were mana of [any
    /// color / `as_color`]" (rule 609.4b), for every cost; narrow it to
    /// some spells with `for_spells`.
    pub fn spend_mana_as_though(
        mana: Option<crate::mana::Color>,
        as_color: Option<crate::mana::Color>,
    ) -> StaticAbility {
        StaticAbility::SpendManaAsThough {
            mana,
            as_color,
            spells: None,
            snow_only: false,
        }
    }

    /// "Mana from snow sources" for a `SpendManaAsThough` (rules 609.4b,
    /// 106.3); other statics unchanged.
    pub fn from_snow_sources(mut self) -> StaticAbility {
        if let StaticAbility::SpendManaAsThough { snow_only, .. } = &mut self {
            *snow_only = true;
        }
        self
    }

    /// "... to cast [filter] spells" (rule 609.4b): a `SpendManaAsThough`
    /// that applies only to casting matching spells.
    pub fn for_spells(mut self, filter: ObjectFilter) -> StaticAbility {
        if let StaticAbility::SpendManaAsThough { spells, .. } = &mut self {
            *spells = Some(filter);
        }
        self
    }

    /// "[Filter permanents] entering the battlefield don't cause abilities
    /// to trigger" (rules 603.6a, 101.1); narrowed to the abilities of some
    /// permanents with `.of_sources(..)`.
    pub fn entering_doesnt_trigger(filter: ObjectFilter) -> StaticAbility {
        StaticAbility::EnteringDoesntTrigger {
            filter,
            sources: None,
        }
    }

    /// "Damage can't be prevented" (rule 615.12).
    pub fn damage_cant_be_prevented() -> StaticAbility {
        StaticAbility::DamageCantBePrevented {
            from: None,
            to: None,
            combat_only: false,
            or_redirected: false,
        }
    }

    /// "Combat damage can't be prevented" (rule 615.12).
    pub fn combat_damage_cant_be_prevented() -> StaticAbility {
        StaticAbility::DamageCantBePrevented {
            from: None,
            to: None,
            combat_only: true,
            or_redirected: false,
        }
    }

    /// "Combat damage that would be dealt by [filter sources] can't be
    /// prevented" (rules 615.12, 120.2a).
    pub fn combat_damage_from_cant_be_prevented(from: ObjectFilter) -> StaticAbility {
        StaticAbility::DamageCantBePrevented {
            from: Some(from),
            to: None,
            combat_only: true,
            or_redirected: false,
        }
    }

    /// "Damage that would be dealt by [filter sources] can't be prevented"
    /// (rule 615.12): all their damage, combat and noncombat (120.2).
    pub fn damage_from_cant_be_prevented(from: ObjectFilter) -> StaticAbility {
        StaticAbility::DamageCantBePrevented {
            from: Some(from),
            to: None,
            combat_only: false,
            or_redirected: false,
        }
    }

    /// "[Filter creatures] dying don't cause abilities to trigger" (rules
    /// 700.4, 603.6c, 603.10a, 101.1; `StaticAbility::DyingDoesntTrigger`).
    pub fn dying_doesnt_trigger(filter: ObjectFilter) -> StaticAbility {
        StaticAbility::DyingDoesntTrigger { filter }
    }

    /// "... don't cause abilities of [sources] to trigger" (rule 603.6a):
    /// an `EnteringDoesntTrigger` that keeps only these permanents'
    /// abilities from triggering. Other statics are unchanged.
    pub fn of_sources(self, sources: ObjectFilter) -> StaticAbility {
        match self {
            StaticAbility::EnteringDoesntTrigger { filter, .. } => {
                StaticAbility::EnteringDoesntTrigger {
                    filter,
                    sources: Some(sources),
                }
            }
            other => other,
        }
    }

    /// "You have [ability]" (`StaticAbility::YouHave`): "you have shroud"
    /// is `StaticAbility::you_have(Ability::Keyword(Keyword::Shroud))`.
    pub fn you_have(ability: Ability) -> StaticAbility {
        StaticAbility::YouHave(Box::new(ability))
    }

    /// "[`to`] have all activated abilities of ..." (rule 613.1f), for a
    /// `HasAbilitiesOf`: the objects matching `to` have them, not this.
    pub fn given_to(mut self, filter: ObjectFilter) -> StaticAbility {
        if let StaticAbility::HasAbilitiesOf { to, .. } = &mut self {
            *to = Some(filter);
        }
        self
    }

    /// "Activated abilities of [sources] cost {N} less to activate" (rules
    /// 602.2b / 601.2f / 118.7a).
    pub fn activation_cost_reduction(sources: ObjectFilter, amount: Amount) -> StaticAbility {
        StaticAbility::ActivationCostReduction {
            sources,
            amount,
            targeting: None,
            min_mana: 0,
            abilities: WhichAbilities::Included,
            activators: None,
        }
    }

    /// "This effect can't reduce the mana in that cost to less than [n]
    /// mana" (rules 601.2f, 118.7a), for an `ActivationCostReduction`.
    pub fn leaving_at_least(mut self, n: u32) -> StaticAbility {
        if let StaticAbility::ActivationCostReduction { min_mana, .. } = &mut self {
            *min_mana = n;
        }
        self
    }

    /// "Activated abilities of [sources] that target [targeting] cost {N}
    /// less to activate" (rules 602.2b / 601.2f / 118.7a), judged with the
    /// chosen targets.
    pub fn activation_cost_reduction_targeting(
        sources: ObjectFilter,
        targeting: ObjectFilter,
        amount: Amount,
    ) -> StaticAbility {
        StaticAbility::ActivationCostReduction {
            sources,
            amount,
            targeting: Some(targeting),
            min_mana: 0,
            abilities: WhichAbilities::Included,
            activators: None,
        }
    }

    /// "[Spells] you cast cost [mana symbols] less to cast" (rules
    /// 118.7b-d): `mana` as printed ("{W}{U}{B}{R}{G}").
    pub fn cost_reduction_mana(spells: ObjectFilter, mana: &str) -> StaticAbility {
        StaticAbility::CostReductionMana {
            spells,
            mana: ManaCost::parse(mana).expect("bad mana cost"),
            per: None,
            colored_only: false,
        }
    }

    /// "This effect reduces only the amount of colored mana you pay", on a
    /// `cost_reduction_mana` (an exception to rule 118.7c).
    pub fn reducing_only_colored_mana(self) -> StaticAbility {
        match self {
            StaticAbility::CostReductionMana {
                spells, mana, per, ..
            } => StaticAbility::CostReductionMana {
                spells,
                mana,
                per,
                colored_only: true,
            },
            other => panic!("reducing_only_colored_mana on {other:?}"),
        }
    }

    /// "... cost [mana symbols] less to cast for each [object matching
    /// `per`]" (rules 118.7b-d): the reduction once per such object.
    pub fn cost_reduction_mana_per(
        spells: ObjectFilter,
        mana: &str,
        per: ObjectFilter,
    ) -> StaticAbility {
        StaticAbility::CostReductionMana {
            spells,
            mana: ManaCost::parse(mana).expect("bad mana cost"),
            per: Some(per),
            colored_only: false,
        }
    }

    /// Rule 603.2d: "if a triggered ability of [sources] triggers, that
    /// ability triggers an additional time".
    pub fn triggers_additional_time(sources: ObjectFilter) -> StaticAbility {
        StaticAbility::TriggersAdditionalTime {
            sources,
            cause: None,
        }
    }

    /// Rule 603.2d: "if [cause] causes a triggered ability of [sources] to
    /// trigger, that ability triggers an additional time" ("a permanent
    /// entering the battlefield": `EventFilter::enters(..)`; "a creature
    /// dying": `EventFilter::dies(..)`).
    pub fn triggers_additional_time_caused_by(
        sources: ObjectFilter,
        cause: EventFilter,
    ) -> StaticAbility {
        StaticAbility::TriggersAdditionalTime {
            sources,
            cause: Some(cause),
        }
    }
}

/// A question about one static ability: whether it's one that's looked for.
/// (Not a type parameter where the body is long: it's asked in some hundred
/// places, and each would be compiled again.)
pub(crate) type AsksStatic<'a> = &'a dyn Fn(&StaticAbility) -> bool;

impl Ability {
    /// "This" in a static ability an effect gives a player ("creatures attack
    /// Gideon Jura if able") is the permanent that gave it, not what stands
    /// for the player's abilities in the command zone. An activated or
    /// triggered ability finds it another way (`GameObject::origin`).
    pub(crate) fn name_source(&mut self, source: crate::ids::ObjectId) {
        use crate::target::{Predicate, SourceRelation};
        struct Named(crate::ids::ObjectId);
        impl crate::walk::Visitor for Named {
            // "Remove an echo counter from this enchantment instead".
            fn objects(&mut self, o: &mut crate::effect::Objects) -> bool {
                if matches!(o, crate::effect::Objects::This) {
                    *o = crate::effect::Objects::Matching(
                        crate::target::ObjectFilter::in_zone(crate::target::FilterZone::Any)
                            .with(Predicate::ObjectIn(vec![self.0])),
                    );
                }
                true
            }
            fn predicate(&mut self, p: &mut Predicate) -> bool {
                if matches!(
                    p,
                    Predicate::Source(SourceRelation::Itself)
                        | Predicate::Is(crate::effect::Objects::This)
                ) {
                    *p = Predicate::ObjectIn(vec![self.0]);
                }
                true
            }
            // "This" in an ability it grants in turn is what has that one.
            fn ability(&mut self, _: &mut Ability) -> bool {
                false
            }
        }
        if let Ability::Static(st) = self {
            crate::walk::Walk::walk(st, &mut Named(source));
        }
    }

    /// Rule 113.6b: a static ability that says it works in its owner's
    /// graveyard ("as long as this card is in your graveyard, ..."): it
    /// functions there, and the card's other abilities don't.
    pub(crate) fn works_in_graveyard(&self) -> bool {
        matches!(self, Ability::Static(StaticAbility::Conditional { condition, .. })
            if condition.says_this_in_graveyard())
    }
    /// Whether this is a static ability matching `pred`, or one that gives
    /// such an ability to something.
    pub(crate) fn says_static(&self, pred: AsksStatic) -> bool {
        fn says(st: &StaticAbility, pred: AsksStatic) -> bool {
            pred(st)
                || match st {
                    StaticAbility::Conditional { ability, .. }
                    | StaticAbility::MayIgnore { ability, .. }
                    | StaticAbility::ForPlayers { ability, .. } => says(ability, pred),
                    StaticAbility::GrantAbility { ability, .. } => ability.says_static(pred),
                    StaticAbility::SetCharacteristics { changes, .. } => {
                        changes.add_abilities.iter().any(|a| a.says_static(pred))
                    }
                    _ => false,
                }
        }
        matches!(self, Ability::Static(st) if says(st, pred))
    }
    /// Rule 113.6g: a static ability of a spell that says it works while
    /// that spell is on the stack ("as long as this spell is on the stack,
    /// ..."): it applies to other objects from there.
    pub(crate) fn works_on_the_stack(&self) -> bool {
        matches!(self, Ability::Static(StaticAbility::Conditional { condition, .. })
            if condition.says_this_on_the_stack())
    }
    /// Rule 113.6b: a static ability that says it works in the command zone
    /// ("as long as [this] is in the command zone or on the battlefield,
    /// ..."): it functions there, and the card's other abilities don't.
    pub(crate) fn works_in_command_zone(&self) -> bool {
        matches!(self, Ability::Static(StaticAbility::Conditional { condition, .. })
            if condition.says_this_in_command_zone())
    }
    /// "As long as [this] isn't on the battlefield, it's [changes]" (rule
    /// 113.6b): in every other zone, on the stack and outside the game.
    pub fn while_not_on_the_battlefield(changes: crate::effect::CharacteristicChanges) -> Ability {
        Ability::Static(StaticAbility::Conditional {
            condition: crate::effect::Condition::this_isnt_on_the_battlefield(),
            ability: Box::new(StaticAbility::SetCharacteristics {
                filter: ObjectFilter::in_zone(crate::target::FilterZone::Any).this(),
                changes,
            }),
        })
    }
    /// Rule 113.6b: whether it's an ability `while_not_on_the_battlefield`
    /// writes.
    pub(crate) fn works_off_the_battlefield(&self) -> bool {
        matches!(self, Ability::Static(StaticAbility::Conditional { condition, ability })
            if *condition == crate::effect::Condition::this_isnt_on_the_battlefield()
                && matches!(&**ability, StaticAbility::SetCharacteristics { filter, .. }
                    if *filter == ObjectFilter::in_zone(crate::target::FilterZone::Any).this()))
    }
    /// Rule 605.1a: an activated mana ability (`ActivatedAbility::mana_ability`).
    pub fn is_mana_ability(&self) -> bool {
        matches!(self, Ability::Activated(a) if a.mana_ability)
    }
    /// "You may cast this card from [your graveyard / exile]" (rules 601.3,
    /// 113.6f).
    pub fn may_cast_this_from(zone: crate::target::FilterZone) -> Ability {
        Ability::MayCastThisFrom(zone)
    }

    /// "You may pay [cost] rather than pay this spell's mana cost" (rule
    /// 118.9), with no condition and nothing but mana.
    pub fn alternative_cost(cost: ManaCost) -> Ability {
        Ability::AlternativeCost {
            cost,
            condition: None,
            additional: vec![],
            spend_only_mana_from: None,
        }
    }

    /// "Spend only mana produced by [sources] to cast it this way" on an
    /// alternative cost (rules 118.9, 601.2h); other abilities unchanged.
    pub fn spending_only_mana_from(mut self, sources: ObjectFilter) -> Ability {
        if let Ability::AlternativeCost {
            spend_only_mana_from,
            ..
        } = &mut self
        {
            *spend_only_mana_from = Some(sources);
        }
        self
    }
}

impl Ability {
    /// `{T}: Add {mana}.`
    pub fn tap_for_mana(mana: ManaType) -> Ability {
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::add_mana(mana))
        })
    }

    /// `{T}: Add {A} or {B}.` / `{T}: Add one mana of any color.`
    pub fn tap_for_mana_of_choice(options: &[ManaType]) -> Ability {
        let effect = Effect::produce(crate::effect::ManaProduce::Choice {
            options: options.to_vec(),
            count: 1,
        });
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(vec![Cost::Tap], vec![], effect)
        })
    }

    /// The types to choose among when it's exactly "{T}: Add {A} or {B}."
    /// ([`Ability::tap_for_mana_of_choice`]), with nothing else to it.
    pub(crate) fn tap_mana_choice(&self) -> Option<&[ManaType]> {
        let Ability::Activated(a) = self else {
            return None;
        };
        let Some(crate::effect::ManaProduce::Choice { options, count: 1 }) =
            a.effect.mana_produced()
        else {
            return None;
        };
        (*self == Ability::tap_for_mana_of_choice(options)).then_some(options)
    }

    pub fn activated(costs: Vec<Cost>, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability::Activated(ActivatedAbility::new(costs, targets, effect))
    }

    /// "[Costs]: Add [mana]": a mana ability (rule 605.1a: no target, could
    /// add mana, not a loyalty ability).
    pub fn mana_ability(costs: Vec<Cost>, effect: Effect) -> Ability {
        Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(costs, vec![], effect)
        })
    }

    /// "[Who] may activate this ability" (rule 602.1b) on an activated
    /// ability; any other ability is returned unchanged.
    pub fn activated_by(self, activator: Activator) -> Ability {
        match self {
            Ability::Activated(a) => Ability::Activated(ActivatedAbility { activator, ..a }),
            other => other,
        }
    }

    /// "Activate only as a sorcery" (rule 602.5d) on an activated ability
    /// (a mana ability too, 605.3a); any other ability is returned
    /// unchanged.
    pub fn activate_only_as_sorcery(self) -> Ability {
        match self {
            Ability::Activated(a) => Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                ..a
            }),
            other => other,
        }
    }

    /// "Activate only as an instant" (rule 602.5e) on an activated ability:
    /// a mana ability that can't be activated while paying a cost
    /// (`ActivatedAbility::only_as_instant`), and so may ask something as it
    /// resolves; any other ability is returned unchanged.
    pub fn activate_only_as_instant(self) -> Ability {
        match self {
            Ability::Activated(a) => Ability::Activated(ActivatedAbility {
                only_as_instant: true,
                ..a
            }),
            other => other,
        }
    }

    /// "Activate only once each turn" (rule 602.5b) on an activated
    /// ability; any other ability is returned unchanged.
    pub fn activate_only_once_each_turn(self) -> Ability {
        match self {
            Ability::Activated(a) => Ability::Activated(ActivatedAbility {
                once_per_turn: true,
                ..a
            }),
            other => other,
        }
    }

    /// "X is [amount]" on an activated ability (rule 107.3c: the text
    /// defines X; its controller doesn't choose it): computed as it's
    /// activated, before its costs are paid. "Remove all [kind] counters
    /// from this: ... the number of counters removed this way" is
    /// `Cost::RemoveXCounters` with X the counters on it (rule 122.1). On
    /// a triggered ability, computed as it triggers
    /// (`TriggeredAbility::x_is`); any other ability is returned unchanged.
    pub fn with_x_is(self, x: Amount) -> Ability {
        match self {
            Ability::Activated(a) => Ability::Activated(ActivatedAbility { x_is: Some(x), ..a }),
            Ability::Triggered(t) => Ability::Triggered(TriggeredAbility { x_is: Some(x), ..t }),
            other => other,
        }
    }

    /// "X can't be 0" / "remove one or more [counters]" on an activated
    /// ability (rules 107.3a, 602.2b: X is announced as it's activated, and
    /// the text forbids a smaller value): activating it with a smaller X is
    /// illegal. Joined with any "activate only if" condition it has; any
    /// other ability is returned unchanged.
    pub fn x_at_least(self, n: u32) -> Ability {
        match self {
            Ability::Activated(mut a) => {
                let minimum = Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: n as i32,
                };
                a.condition = Some(match a.condition.take() {
                    Some(c) => Condition::All(vec![c, minimum]),
                    None => minimum,
                });
                Ability::Activated(a)
            }
            other => other,
        }
    }

    /// A loyalty ability (rules 113.5, 606): `[+N or -N]: [effect]`.
    pub fn loyalty(change: i32, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(vec![Cost::Loyalty(change)], targets, effect)
        })
    }

    /// A "[−X]: [effect]" loyalty ability (rule 107.7): X is chosen as it's
    /// activated and removed from the permanent.
    pub fn loyalty_minus_x(targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(vec![Cost::LoyaltyMinusX], targets, effect)
        })
    }

    /// "Enchant creature".
    pub fn enchant(filter: ObjectFilter) -> Ability {
        Ability::Enchant(filter)
    }

    /// "[Filter] have [keyword]".
    pub fn grant(filter: ObjectFilter, keyword: Keyword) -> Ability {
        Ability::Static(StaticAbility::GrantAbility {
            filter,
            ability: Box::new(Ability::Keyword(keyword)),
        })
    }

    pub fn triggered(trigger: Trigger, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability::Triggered(TriggeredAbility::new(trigger, targets, effect))
    }

    /// A triggered ability with an intervening "if" (rule 603.4).
    pub fn triggered_if(
        trigger: Trigger,
        condition: Condition,
        targets: Vec<TargetSpec>,
        effect: Effect,
    ) -> Ability {
        Ability::Triggered(TriggeredAbility {
            condition: Some(condition),
            ..TriggeredAbility::new(trigger, targets, effect)
        })
    }

    /// A modal triggered ability (rule 700.2; the mode is chosen as it is
    /// put on the stack, 603.3c). `once` = "choose one that hasn't been chosen".
    pub fn triggered_modal(
        trigger: Trigger,
        condition: Option<Condition>,
        modes: Vec<(Vec<TargetSpec>, Effect)>,
        once: bool,
    ) -> Ability {
        Ability::Triggered(TriggeredAbility {
            condition,
            modes: modes
                .into_iter()
                .map(|(targets, effect)| SpellMode::new(targets, effect))
                .collect(),
            modes_once: once,
            ..TriggeredAbility::new(trigger, vec![], Effect::Sequence(vec![]))
        })
    }

    /// A modal triggered ability that chooses `n` different modes ("Choose
    /// two —", rule 700.2d), each resolving in the order chosen.
    pub fn triggered_modal_choose(
        trigger: Trigger,
        condition: Option<Condition>,
        n: u32,
        modes: Vec<(Vec<TargetSpec>, Effect)>,
    ) -> Ability {
        match Self::triggered_modal(trigger, condition, modes, false) {
            Ability::Triggered(mut t) => {
                t.choose = n;
                Ability::Triggered(t)
            }
            _ => unreachable!(),
        }
    }

    /// "Choose one that hasn't been chosen —" (rule 700.2) for a modal
    /// triggered or activated ability.
    pub fn modes_once(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.modes_once = true;
                Ability::Triggered(t)
            }
            Ability::Activated(mut a) => {
                a.modes_once = true;
                Ability::Activated(a)
            }
            other => other,
        }
    }

    /// "Choose one at random —" for a modal triggered ability (rules
    /// 700.2, 700.2b): nobody chooses its mode.
    pub fn modes_at_random(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.modes_at_random = true;
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "Choose one that hasn't been chosen this turn —" (rule 700.2).
    pub fn modes_once_each_turn(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.modes_once_each_turn = true;
                Ability::Triggered(t)
            }
            Ability::Activated(mut a) => {
                a.modes_once_each_turn = true;
                Ability::Activated(a)
            }
            other => other,
        }
    }

    /// "Choose [up to] X —" for a modal triggered ability (rule 700.2d), X
    /// computed as it's put on the stack; with `choosing_up_to`, fewer.
    pub fn choosing_amount(self, x: Amount) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.choose_amount = Some(x);
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "Choose one or both" / "choose one or more —" for a modal
    /// triggered ability (rule 700.2d): between `min` and its `choose`
    /// modes.
    pub fn choosing_at_least(self, min: u32) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.choose_up_to = true;
                t.choose_min = Some(min);
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "You may choose [N] —" for a modal triggered ability (rule 700.2):
    /// no mode, or exactly its `choose` modes (written as "up to N, at
    /// least N", which no other text means: `choose_up_to` with
    /// `choose_min` equal to `choose`).
    pub fn choosing_all_or_none(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.choose_up_to = true;
                t.choose_min = Some(t.choose.max(1));
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "Choose up to [one / N] —" for a modal triggered ability (rule
    /// 700.2b): no mode (or fewer than N) may be chosen.
    pub fn choosing_up_to(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.choose_up_to = true;
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "This ability triggers only once." (rule 603.2: for the object's
    /// lifetime; a new object, 400.7, may trigger it again). Leaves anything
    /// but a triggered ability unchanged.
    pub fn triggers_only_once(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.once_ever = true;
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "This ability triggers only once each turn." on a triggered ability
    /// built otherwise (with an intervening "if", say). Leaves anything but
    /// a triggered ability unchanged.
    pub fn triggers_only_once_each_turn(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.once_per_turn = true;
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "This ability triggers only [twice] each turn" (rule 603.2h).
    pub fn triggers_only_times_each_turn(self, times: u32) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.times_per_turn = Some(times);
                Ability::Triggered(t)
            }
            other => other,
        }
    }

    /// "This ability triggers only once each turn."
    pub fn triggered_once_per_turn(
        trigger: Trigger,
        targets: Vec<TargetSpec>,
        effect: Effect,
    ) -> Ability {
        Ability::Triggered(TriggeredAbility {
            once_per_turn: true,
            ..TriggeredAbility::new(trigger, targets, effect)
        })
    }

    /// A triggered ability that works while the card is in a graveyard (113.6).
    pub fn triggered_from_graveyard(
        trigger: Trigger,
        condition: Option<Condition>,
        targets: Vec<TargetSpec>,
        effect: Effect,
    ) -> Ability {
        Ability::Triggered(TriggeredAbility {
            condition,
            functions_in: FunctionsIn::Graveyard,
            ..TriggeredAbility::new(trigger, targets, effect)
        })
    }

    /// A triggered ability that works while the card is face up in exile
    /// (rule 113.6b: "if this card is exiled with an egg counter on it").
    pub fn triggered_in_exile(
        trigger: Trigger,
        condition: Option<Condition>,
        targets: Vec<TargetSpec>,
        effect: Effect,
    ) -> Ability {
        Ability::Triggered(TriggeredAbility {
            condition,
            functions_in: FunctionsIn::Exile,
            ..TriggeredAbility::new(trigger, targets, effect)
        })
    }

    /// "Eminence — [trigger], if [this] is in the command zone or on the
    /// battlefield, [effect]" (rules 113.6b, 603.4, 207.2c): it functions in
    /// both, and checks again as it resolves. The static form is
    /// `Ability::as_long_as(Condition::this_in_command_zone_or_on_battlefield(), ..)`.
    pub fn eminence(trigger: Trigger, targets: Vec<TargetSpec>, effect: Effect) -> Ability {
        Ability::Triggered(TriggeredAbility {
            condition: Some(Condition::this_in_command_zone_or_on_battlefield()),
            functions_in: FunctionsIn::CommandOrBattlefield,
            ..TriggeredAbility::new(trigger, targets, effect)
        })
    }

    /// A triggered ability that works only while the card is in the command
    /// zone ("if [this] is in the command zone", rule 113.6b).
    pub fn triggered_in_command_zone(
        trigger: Trigger,
        targets: Vec<TargetSpec>,
        effect: Effect,
    ) -> Ability {
        Ability::Triggered(TriggeredAbility {
            condition: Some(Condition::this_in_command_zone()),
            functions_in: FunctionsIn::Command,
            ..TriggeredAbility::new(trigger, targets, effect)
        })
    }

    /// "At the beginning of your first upkeep, if [this] is in your command
    /// zone, [effect]" (rules 113.6b, 503.1).
    pub fn at_your_first_upkeep_in_command_zone(effect: Effect) -> Ability {
        Ability::Triggered(TriggeredAbility {
            condition: Some(Condition::All(vec![
                Condition::your_first_upkeep(),
                Condition::this_in_command_zone(),
            ])),
            functions_in: FunctionsIn::Command,
            ..TriggeredAbility::new(Trigger::your_upkeep(), vec![], effect)
        })
    }

    pub fn when_enters(effect: Effect) -> Ability {
        Self::triggered(Trigger::this_enters(), vec![], effect)
    }

    /// The ability as written, without the granter a static ability
    /// recorded on it as it granted it (rule 201.5a,
    /// `ActivatedAbility::granted_by` / `TriggeredAbility::granted_by`): for
    /// comparing a granted ability with a printed one.
    pub fn without_granter(&self) -> Ability {
        match self {
            Ability::Activated(a) => Ability::Activated(ActivatedAbility {
                granted_by: None,
                ..a.clone()
            }),
            Ability::Triggered(t) => Ability::Triggered(TriggeredAbility {
                granted_by: None,
                ..t.clone()
            }),
            Ability::BeamMeUp {
                cost, cant_return, ..
            } => Ability::BeamMeUp {
                cost: cost.clone(),
                cant_return: cant_return.clone(),
                granted_by: None,
            },
            other => other.clone(),
        }
    }

    pub fn when_dies(effect: Effect) -> Ability {
        Self::triggered(Trigger::this_dies(), vec![], effect)
    }

    /// "Do this only once each turn" (rule 603.2h) on a triggered ability.
    pub fn do_only_once_each_turn(self) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.do_only_once_each_turn = true;
                Ability::Triggered(t)
            }
            other => panic!("only triggered abilities: {other:?}"),
        }
    }

    /// The ability's oracle text, shown when it's on the stack. Every
    /// triggered and activated (non-mana) ability of a card carries one;
    /// keyword builders (`prowess`, `ward`, `crew`) set their own.
    pub fn with_text(self, text: &str) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.text = Some(text.to_string());
                Ability::Triggered(t)
            }
            Ability::Activated(mut a) => {
                a.text = Some(text.to_string());
                Ability::Activated(a)
            }
            other => panic!("only triggered and activated abilities have text: {other:?}"),
        }
    }

    /// "This ability can't be copied" on an activated ability (rule
    /// 113.6g).
    pub fn cant_be_copied(self) -> Ability {
        match self {
            Ability::Activated(mut a) => {
                a.cant_be_copied = true;
                Ability::Activated(a)
            }
            other => panic!("only an activated ability is marked so: {other:?}"),
        }
    }

    /// "[Player] chooses target ..." on a triggered ability (rules 603.3d /
    /// 601.2c): its targets are chosen by the player `chooser` denotes as
    /// it triggers (`TriggeredAbility::targets_chosen_by`).
    pub fn targets_chosen_by(self, chooser: crate::effect::PlayerRef) -> Ability {
        match self {
            Ability::Triggered(mut t) => {
                t.targets_chosen_by = Some(chooser);
                Ability::Triggered(t)
            }
            other => panic!("only a triggered ability's targets are chosen so: {other:?}"),
        }
    }

    /// "This spell has flash as long as [condition]": a static ability
    /// granting the spell flash, which functions only on the stack (rule
    /// 113.6e), where the spell has flash while the condition holds (layer
    /// 6, so "a spell that has flash" sees it); rule 601.3d: its controller
    /// may begin to cast it as though it had flash if the condition is met.
    /// (Unlike "you may cast this spell as though it had flash if ...",
    /// `Ability::FlashIf`, which never gives the spell flash.)
    pub fn has_flash_as_long_as(condition: Condition) -> Ability {
        Self::as_long_as(
            condition,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::in_zone(FilterZone::Stack).this(),
                ability: Box::new(Ability::Keyword(Keyword::Flash)),
            },
        )
    }

    /// Rule 601.3d: the condition of "this spell has flash as long as
    /// [condition]" (`Ability::has_flash_as_long_as`), under which the
    /// spell may begin to be cast as though it had flash.
    pub fn flash_on_the_stack_if(&self) -> Option<&Condition> {
        let Ability::Static(StaticAbility::Conditional { condition, ability }) = self else {
            return None;
        };
        match &**ability {
            StaticAbility::GrantAbility { filter, ability }
                if filter.zone == FilterZone::Stack
                    && filter.is_only_itself()
                    && **ability == Ability::Keyword(Keyword::Flash) =>
            {
                Some(condition)
            }
            _ => None,
        }
    }

    /// "Spend only mana produced by [sources] to cast this spell" (rules
    /// 106.6, 601.2h).
    pub fn spend_only_mana_from(sources: ObjectFilter) -> Ability {
        Ability::SpendOnlyManaFrom(sources)
    }

    /// "You can't spend mana to cast this spell" (rule 601.2h): no source's
    /// mana may pay for it. What pays for mana in its cost without being
    /// mana still does (convoke 702.51a, delve 702.66a).
    pub fn cant_spend_mana_to_cast() -> Ability {
        Ability::SpendOnlyManaFrom(ObjectFilter::nothing())
    }

    /// "As long as [condition], [static ability]".
    pub fn as_long_as(condition: Condition, ability: StaticAbility) -> Ability {
        Ability::Static(StaticAbility::Conditional {
            condition,
            ability: Box::new(ability),
        })
    }

    pub fn when_attacks(effect: Effect) -> Ability {
        Self::triggered(Trigger::this_attacks(), vec![], effect)
    }

    /// An activated ability restricted to once each turn (rule 602.5b).
    pub fn activated_once_per_turn(
        costs: Vec<Cost>,
        targets: Vec<TargetSpec>,
        effect: Effect,
    ) -> Ability {
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::new(costs, targets, effect)
        })
    }

    /// "[This] is also a [type], [type], and [type]" (rules 604.3, 613.3):
    /// a characteristic-defining ability adding creature types.
    pub fn is_also_creature_types(subtypes: &[&str]) -> Ability {
        Ability::Static(StaticAbility::CharacteristicSubtypes(
            subtypes.iter().map(|s| s.to_string()).collect(),
        ))
    }

    pub fn enters_tapped() -> Ability {
        Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::attached_self(),
        })
    }

    /// "[Cost]: [Effect]. Activate only as a sorcery." (rule 602.5d).
    pub fn activated_sorcery(
        costs: Vec<Cost>,
        targets: Vec<TargetSpec>,
        effect: Effect,
    ) -> Ability {
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(costs, targets, effect)
        })
    }

    /// "As this enters, sacrifice any number of [filter]" (rule 614.13),
    /// entering with `counters_each` +1/+1 counters for each.
    pub fn as_enters_sacrifice(filter: ObjectFilter, counters_each: u32) -> Ability {
        Ability::Static(StaticAbility::AsEntersSacrifice {
            filter,
            counters_each,
            becomes_their_total: false,
        })
    }

    /// "As this enters, exile any number of [filter]" (rule 614.13).
    pub fn as_enters_exile(filter: ObjectFilter) -> Ability {
        Ability::Static(StaticAbility::AsEntersExile {
            filter,
            max: None,
            min: None,
            then: None,
        })
    }

    /// "As this enters, exile [n] [filter]" (rules 614.13, 609.3: as many
    /// as there are, when fewer).
    pub fn as_enters_exile_exactly(filter: ObjectFilter, n: Amount) -> Ability {
        Ability::Static(StaticAbility::AsEntersExile {
            filter,
            max: Some(n.clone()),
            min: Some(n),
            then: None,
        })
    }

    /// "As this enters, exile up to [max] [filter]. It enters with [then,
    /// over the cards exiled this way]" (rules 614.13, 107.3m, 614.1c).
    pub fn as_enters_exile_up_to(filter: ObjectFilter, max: Amount, then: Effect) -> Ability {
        Ability::Static(StaticAbility::AsEntersExile {
            filter,
            max: Some(max),
            min: None,
            then: Some(Box::new(then)),
        })
    }

    /// "As this enters, choose a [filter]" (rule 614.12a), with `then` done
    /// to the chosen object as it enters (614.1c), if any.
    pub fn as_enters_choose_object(filter: ObjectFilter, then: Option<Effect>) -> Ability {
        Ability::Static(StaticAbility::AsEntersChooseObject {
            filter,
            then: then.map(Box::new),
            optional: false,
            count: 1,
            any_number: false,
        })
    }

    /// "As this enters, you may [do something to] a [filter]. If you do,
    /// [then]" (rules 614.12a, 614.1c): `then` follows only if an object
    /// was chosen, with it as `Name::CHOSEN`.
    pub fn as_enters_may_choose_object(filter: ObjectFilter, then: Effect) -> Ability {
        Ability::Static(StaticAbility::AsEntersChooseObject {
            filter,
            then: Some(Box::new(then)),
            optional: true,
            count: 1,
            any_number: false,
        })
    }

    /// "As this enters, you may [put] N [filter objects] [somewhere]. If you
    /// do, [then]" (rules 614.12a, 614.1c): exactly `count` different
    /// objects, or none; `then` follows only if they were chosen, with them
    /// as `Name::CHOSEN`.
    pub fn as_enters_may_choose_objects(filter: ObjectFilter, count: u32, then: Effect) -> Ability {
        Ability::Static(StaticAbility::AsEntersChooseObject {
            filter,
            then: Some(Box::new(then)),
            optional: true,
            count,
            any_number: false,
        })
    }

    /// "As this enters, you may reveal any number of [filter cards]. [Then,
    /// with the cards revealed this way]" (rules 614.12a, 614.1c, 107.1c):
    /// any number of different objects, none included; `then` follows with
    /// them as `Name::CHOSEN` (none when none was chosen).
    pub fn as_enters_may_choose_any_number(filter: ObjectFilter, then: Effect) -> Ability {
        Ability::Static(StaticAbility::AsEntersChooseObject {
            filter,
            then: Some(Box::new(then)),
            optional: true,
            count: 1,
            any_number: true,
        })
    }

    /// "As this becomes attached to [an object matching `to`], choose a
    /// [kind]" (rules 701.3a, 607.2d).
    pub fn as_becomes_attached_choose(to: ObjectFilter, kind: EnterChoiceKind) -> Ability {
        Ability::Static(StaticAbility::AsBecomesAttachedChoose { to, kind })
    }

    /// "As this enters, choose a [kind]".
    pub fn as_enters_choose(kind: EnterChoiceKind) -> Ability {
        Ability::Static(StaticAbility::AsEntersChoose {
            kind,
            look_at_opponents_hand: false,
            among: vec![],
            among_opponents_hands: false,
            by_opponent: false,
            abilities: vec![],
        })
    }

    /// "As this enters, an opponent chooses a [kind]" (rule 614.12a).
    pub fn as_enters_opponent_chooses(kind: EnterChoiceKind) -> Ability {
        Ability::Static(StaticAbility::AsEntersChoose {
            kind,
            look_at_opponents_hand: false,
            among: vec![],
            among_opponents_hands: false,
            by_opponent: true,
            abilities: vec![],
        })
    }

    /// "As this enters, each opponent reveals their hand. You choose the
    /// name of a [kind] card revealed this way" (rules 701.20a, 614.12a).
    pub fn as_enters_choose_among_opponents_hands(kind: EnterChoiceKind) -> Ability {
        Ability::Static(StaticAbility::AsEntersChoose {
            kind,
            look_at_opponents_hand: false,
            among: vec![],
            among_opponents_hands: true,
            by_opponent: false,
            abilities: vec![],
        })
    }

    /// "As this enters, choose [A, B, or C]" (rule 614.12a): a choice of
    /// `kind` limited to the answers listed ("choose Elemental, Elf, ...,
    /// or Treefolk"; "a card type other than creature" lists the others).
    pub fn as_enters_choose_among(kind: EnterChoiceKind, among: &[&str]) -> Ability {
        Ability::Static(StaticAbility::AsEntersChoose {
            kind,
            look_at_opponents_hand: false,
            among: among.iter().map(|a| a.to_string()).collect(),
            among_opponents_hands: false,
            by_opponent: false,
            abilities: vec![],
        })
    }

    /// "As this enters, choose [`count`] abilities from among [`among`]"
    /// (rules 607.2d, 614.12a) and the linked "[objects `filter` matches]
    /// have each of the chosen abilities": both abilities.
    pub fn as_enters_choose_abilities(
        count: usize,
        among: &[Keyword],
        filter: ObjectFilter,
    ) -> Vec<Ability> {
        let mut options: Vec<Vec<Keyword>> = vec![vec![]];
        for _ in 0..count {
            // Each choice so far with one listed after its last.
            options = options
                .iter()
                .flat_map(|chosen| {
                    let after = chosen
                        .last()
                        .and_then(|last| among.iter().position(|k| k == last))
                        .map_or(0, |i| i + 1);
                    among[after..]
                        .iter()
                        .map(|k| [chosen.as_slice(), std::slice::from_ref(k)].concat())
                })
                .collect();
        }
        let granted = among.iter().map(|k| {
            let with_it = options
                .iter()
                .enumerate()
                .filter(|(_, o)| o.contains(k))
                .map(|(i, _)| Condition::AnchorWordChosen(i))
                .collect();
            Ability::as_long_as(
                Condition::Any(with_it),
                StaticAbility::GrantAbility {
                    filter: filter.clone(),
                    ability: Box::new(Ability::Keyword(*k)),
                },
            )
        });
        let granted: Vec<Ability> = granted.collect();
        let mut all = vec![Ability::Static(StaticAbility::AsEntersChoose {
            kind: EnterChoiceKind::AnchorWord,
            look_at_opponents_hand: false,
            among: vec![],
            among_opponents_hands: false,
            by_opponent: false,
            abilities: options,
        })];
        all.extend(granted);
        all
    }

    /// "As this enters, it becomes your choice of ..." (rule 208.2b).
    pub fn as_enters_becomes(options: Vec<crate::effect::CharacteristicChanges>) -> Ability {
        Ability::Static(StaticAbility::AsEntersBecomes {
            options,
            by_coin_flip: false,
        })
    }

    /// "As this enters, flip a coin. If the coin comes up heads, it enters
    /// as [heads]. If it comes up tails, it enters as [tails]" (rules
    /// 705.1-705.2, 614.1c).
    pub fn as_enters_flip_coin_becomes(
        heads: crate::effect::CharacteristicChanges,
        tails: crate::effect::CharacteristicChanges,
    ) -> Ability {
        Ability::Static(StaticAbility::AsEntersBecomes {
            options: vec![heads, tails],
            by_coin_flip: true,
        })
    }

    /// "[Filter] get +P/+T".
    pub fn anthem(filter: ObjectFilter, power: i32, toughness: i32) -> Ability {
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter,
            power: Amount::Fixed(power),
            toughness: Amount::Fixed(toughness),
        })
    }
}

/// `Cost::ReturnMatching`'s fields, or the filter alone it was before it had
/// a count (one permanent).
fn return_matching_or_filter<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<(ObjectFilter, u32), D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Fields { filter: ObjectFilter, count: u32 },
        Filter(ObjectFilter),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Fields { filter, count } => (filter, count),
        Saved::Filter(filter) => (filter, 1),
    })
}

/// `Ability::Bestow`'s fields, or the mana cost alone it was saved as before
/// its cost had other parts.
fn bestow_or_mana<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<(ManaCost, Vec<Cost>), D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Fields {
            cost: ManaCost,
            #[serde(default)]
            additional: Vec<Cost>,
        },
        Mana(ManaCost),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Fields { cost, additional } => (cost, additional),
        Saved::Mana(cost) => (cost, vec![]),
    })
}

/// `Ability::Foretell`'s, `Ability::Madness`'s, `Ability::Miracle`'s, `Ability::Blitz`'s or `Ability::Emerge`'s cost, or the mana cost
/// alone it was saved as before it could be derived (`KeywordCost::Mana`).
fn keyword_cost_or_mana<'de, D: serde::Deserializer<'de>>(d: D) -> Result<KeywordCost, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Cost(KeywordCost),
        Mana(ManaCost),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Cost(c) => c,
        Saved::Mana(m) => KeywordCost::Mana(m),
    })
}

/// Rules 106.6 / 118.9 / 601.2h: the only sources whose mana may pay for a
/// spell with these abilities as cast: its own "spend only mana produced
/// by [sources] to cast this spell", and, cast for its printed alternative
/// cost (`alternative`), that cost's "to cast it this way". With both, the
/// mana must come from sources matching both.
pub fn spend_only_mana_from(abilities: &[Ability], alternative: bool) -> Option<ObjectFilter> {
    let always = abilities.iter().find_map(|a| match a {
        Ability::SpendOnlyManaFrom(f) => Some(f.clone()),
        _ => None,
    });
    let this_way = if alternative {
        abilities.iter().find_map(|a| match a {
            Ability::AlternativeCost {
                spend_only_mana_from,
                ..
            } => spend_only_mana_from.clone(),
            _ => None,
        })
    } else {
        None
    };
    match (always, this_way) {
        (Some(mut a), Some(b)) => {
            a.all.extend(b.all);
            Some(a)
        }
        (a, b) => a.or(b),
    }
}
