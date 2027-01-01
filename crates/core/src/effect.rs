//! Effects (rule 609) as data. Every spell and ability's rules text is
//! expressed as an `Effect` tree so that card definitions are plain data:
//! serializable, inspectable and testable without closures.
//!
//! Rules embodied here: 609.6: some continuous effects are replacement or
//! prevention effects (`StaticAbility::Replace` / `Prevent`); 609.1: an effect is what a resolving spell or ability
//! does; 610.1: one-shot effects (damage, destroy, create a token, move an
//! object, ...); 611.1 / 611.2: continuous effects with a stated duration
//! ("until end of turn"); 115.10 / 115.10a-b: effects can affect things they
//! don't target ("each creature", "you") without those being targets
//! (`ObjectFilter`, `PlayerRef`); 109.5: "you" means the controller
//! (`PlayerRef::Controller`); 107.2 / 609.3: an amount that can't be determined
//! (a target that's gone) is 0 and the effect does as much as it can; 701.6a
//! counter, 701.7a create, 701.8a destroy, 701.13a exile, 701.26a-b tap and
//! untap: the keyword actions used here, along with 701.3 attach, 701.10
//! double, 701.12 exchange, 701.14 fight, 701.16 investigate, 701.17 mill,
//! 701.19 regenerate, 701.22 scry, 701.24 shuffle, 701.25 surveil, 701.34
//! proliferate and 701.46 adapt (see the variants and builders below).

mod amounts;
mod builders;
mod changes;
mod conditions;
mod costs;
mod damage;
mod destinations;
mod mana;
mod objects;
mod playing;

use crate::card::{CardDefinition, CardType};
use crate::ids::{ObjectId, PlayerId};
use crate::name::Name;
use crate::object::CounterKind;
use crate::target::{FilterZone, ObjectFilter};
use amounts::optional_amount_or_number;
pub use amounts::{Aggregate, Amount, ManaSpent, Quantity};
pub(crate) use amounts::{amount_or_number, option_amount_or_number};
pub use changes::{AbilitiesOf, CharacteristicChanges, ForAsLongAs, TextWord, TextWordKind};
pub use conditions::Condition;
pub(crate) use conditions::{WhenCast, when_cast_parts};
pub use costs::{OfferedCost, ResolutionCost};
pub(crate) use costs::{is_zero, offered_or_mana_cost};
pub use damage::{DamageShield, DamageTo, ShieldAction};
pub use destinations::{
    CardDestination, CounteredDestination, ExileUntil, LibraryPosition, RestDestination,
    RevealedChoice,
};
pub use mana::ManaProduce;
pub(crate) use mana::{different_colors, is_of_different_colors};
pub(crate) use objects::object_or_saved_target;
pub use objects::{Objects, PlayerRef, That};
use objects::{
    attached_to_or_objects, is_one_card, objects_or_filter, objects_or_target_index, one_card,
    saved_sacrifice,
};
pub use playing::{CardSource, PlayTerms, PlayUntil};
use serde::{Deserialize, Serialize};

/// Rules 709.5f-g: what `Effect::ChangeDoor` does to a Room's doors.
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
pub enum DoorChange {
    /// Rule 709.5f: "unlock a locked door": a locked half of it gets its
    /// unlocked designation.
    Unlock,
    /// Rules 709.5f-g: "lock or unlock a door": a locked half becomes
    /// unlocked, or an unlocked half loses its designation.
    LockOrUnlock,
    /// That half becomes unlocked (`unlocked`) or locked: the door chosen.
    Set {
        door: crate::card::SplitHalf,
        unlocked: bool,
    },
}

/// What a copy of a spell targets (rule 707.10: a copy copies the
/// original's targets).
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
pub enum CopyTargets {
    /// "You may choose new targets for the copy" (rule 707.10c): the copy
    /// starts with the original's targets and its controller may change
    /// any of them.
    #[default]
    MayChooseNew,
    /// "Copy that spell" with nothing said about targets (rule 707.10):
    /// the copy has the original's targets, unchanged.
    Same,
    /// "The copy targets [object]" (rule 707.10e): every target of the
    /// copy is the first object this denotes; if it isn't a legal target
    /// for each of them, no copy is created.
    Become(Objects),
}

impl CopyTargets {
    fn is_default(&self) -> bool {
        *self == CopyTargets::MayChooseNew
    }

    /// Reads a saved `copy_targets`: today's form, or the form before
    /// `CopyTargets` (an optional `Objects`, which was "the copy targets
    /// [object]"; absent or `null` chose new targets).
    fn deserialize_saved<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Saved {
            Now(CopyTargets),
            Before(Option<Objects>),
        }
        Ok(match Saved::deserialize(d)? {
            Saved::Now(t) => t,
            Saved::Before(Some(o)) => CopyTargets::Become(o),
            Saved::Before(None) => CopyTargets::MayChooseNew,
        })
    }
}

/// How far an instruction to copy a spell has come: an effect replacing it
/// ("if you would copy a spell one or more times, instead copy it that many
/// times plus an additional time", `ProposedEvent::SpellCopied`) applies to
/// the whole instruction, once (rules 614.1a, 614.5).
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
pub enum CopyStage {
    /// No copy made yet.
    #[default]
    Begins,
    /// The additional copies: "you may choose new targets for the
    /// additional copy", whatever the instruction says of its own.
    Additional,
    /// The copies the instruction still makes.
    GoesOn,
}

impl CopyStage {
    fn is_begins(&self) -> bool {
        *self == CopyStage::Begins
    }
}

/// One-shot effects (rule 610) and the continuous effects (rule 611) an
/// effect can create. `target` fields index into the targets chosen for the
/// spell or ability; an effect whose target became illegal does nothing
/// (rule 608.2b). Filters are evaluated for the controller ("you") with the
/// spell or ability's source as "this".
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
#[walk(node = effect)]
pub enum Effect {
    /// Rule 608.2c: instructions in the order written.
    Sequence(Vec<Effect>),
    /// Do `then` if the condition holds, otherwise `otherwise`. "If [this
    /// spell was kicked], [it deals 4 damage] instead" is a self-replacement
    /// effect (rule 614.15): `then` replaces `otherwise` as the spell
    /// resolves, before the event exists, so it is applied before any other
    /// replacement effect (616.1a).
    If {
        condition: Condition,
        then: Box<Effect>,
        otherwise: Option<Box<Effect>>,
    },
    /// "You may [effect]": the controller decides as it resolves (rule 603.5,
    /// 608.2d).
    Optional {
        effect: Box<Effect>,
    },
    /// "Choose [one of these] at random" (rule 608.2d: no player chooses;
    /// `state.rng`): one of the effects whose condition holds now, each
    /// as likely; none if no condition holds ("a kind of counter at random
    /// that this creature doesn't have on it").
    AtRandom(Vec<(Condition, Effect)>),
    /// "Move all counters from [from] onto [to]" (rule 122.5): every kind
    /// at once; a counter that can't be moved (the same object, or one
    /// that can't have counters of its kind put on it) stays.
    MoveAllCounters {
        from: Objects,
        to: Objects,
    },
    /// "Move any number of counters from among [from] onto [to]" (rule
    /// 122.5): the controller chooses how many of each kind leave each of
    /// them, any number or none (608.2d), and they all move at once; a
    /// counter that can't be moved stays, as for `MoveAllCounters`.
    MoveAnyCounters {
        from: Objects,
        to: Objects,
    },
    /// "Move a counter of each kind not on [to] from [from] onto [to]" (rule
    /// 122.5): one of each kind `from` has and `to`, as this resolves,
    /// doesn't, all at once; one `to` can't have stays.
    MoveCounterOfEachNewKind {
        from: Objects,
        to: Objects,
    },
    /// "Move one or more counters from [from] onto [to]" (rules 122.5,
    /// 608.2d): the controller chooses how many of each kind `to` can have,
    /// at least one in all if there is one; its number (`Amount::named`) is
    /// the number moved.
    MoveChosenCounters {
        from: Objects,
        to: Objects,
    },
    /// "Put one of each of those kinds of counters on [on]" (rule 122.6):
    /// the kinds put on what the triggering events were about.
    PutCountersOfThoseKinds {
        on: Objects,
    },
    /// "Note a creature type that hasn't been noted for [this]" (rules
    /// 607.2e, 608.2d): it's the source's chosen type too ("that type"). With
    /// `chosen` (engine-internal), the type was chosen.
    NoteCreatureType {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        chosen: bool,
    },
    /// "[It gains] your choice of [A], [B] or [C]": the controller chooses
    /// one of these as the effect applies (rule 608.2d); it isn't modal
    /// (700.2), so nothing is chosen before it resolves.
    ChoiceOf(Vec<Effect>),
    /// "Each [player] does [effect]": the effect runs once per player with
    /// `PlayerRef::ThatPlayer` / `ControllerFilter::ThatPlayer` bound to
    /// them, in APNAP order (rule 101.4).
    ForEachPlayer {
        players: PlayerRef,
        effect: Box<Effect>,
    },
    /// "Each player may [effect]" (rules 101.4, 608.2e): each of them in
    /// APNAP order says whether they do, and then `effect` is followed once
    /// for all of those who said so, `PlayerRef::EachWhoDoes`.
    EachPlayerMay {
        players: PlayerRef,
        effect: Box<Effect>,
    },
    /// Engine-internal: binds "that player" for `ForEachPlayer`.
    BindPlayer(Option<PlayerId>),
    /// "Each player may draw a card" (rule 101.4: every player chooses, in
    /// turn order, and then the actions happen): within a `ForEachPlayer`,
    /// what "that player" has just chosen to do waits for the
    /// `WhatTheyChose` after it, when every player has chosen. Written with
    /// `Effect::each_chooses`.
    OnceAllHaveChosen(Box<Effect>),
    /// Rule 101.4: what each player chose (`OnceAllHaveChosen`, each
    /// binding its player), done now, in the order they chose (121.2c: draws
    /// happen in turn order). Empty in a card's text.
    WhatTheyChose(Vec<Effect>),
    /// "For each of those [objects], [effect involving it]" (rule 608.2c):
    /// the effect runs once per object `what` denotes (determined as it
    /// begins), in turn, with that object as `Objects::Affected` ("it").
    ForEachObject {
        what: Objects,
        effect: Box<Effect>,
    },
    /// Engine-internal: binds "it" (`Objects::Affected`) for
    /// `ForEachObject`.
    BindAffected(Option<ObjectId>),
    /// "Reorder your graveyard as you choose" (rule 404.2: an effect lets a
    /// player change the order of their graveyard): each player this names
    /// arranges every card in their graveyard (`EffectChoice::ArrangeGraveyard`;
    /// nothing to choose with fewer than two).
    ArrangeGraveyard(PlayerRef),
    /// "Reorder your graveyard at random" (rule 404.2: an effect changes the
    /// order of a graveyard; `state.rng`): each graveyard of the players
    /// this names is put into a random order.
    ReorderGraveyardAtRandom(PlayerRef),
    /// "[Effect] N times" ("proliferate X times"): the instruction followed
    /// `times` times in a row (rule 608.2c), the number determined once, as
    /// it begins (107.3c: an X the text defines is computed on resolution).
    Repeat {
        times: Amount,
        effect: Box<Effect>,
    },
    /// "[Effect]. If [condition], repeat this process" (rule 608.2c): the
    /// instruction, then the condition, judged on what it just did ("if
    /// two or more of those cards have the same name"), and again while it
    /// holds; how many times isn't known as it begins.
    RepeatWhile {
        effect: Box<Effect>,
        condition: Condition,
    },
    /// A process whose own instructions say when to go through it again:
    /// `effect`, in which `RepeatProcess` is "repeat this process" (rule
    /// 608.2c; "destroy target creature you control unless you pay {3} and
    /// repeat this process").
    Process(Box<Effect>),
    /// "Repeat this process": the `Process` being followed, from its start,
    /// before whatever is left.
    RepeatProcess,
    /// "[Effect]. You may repeat this process any number of times" (rules
    /// 608.2c, 608.2d): the instruction, then its controller's yes/no
    /// (`Effect::Optional`) to do it again, as often as they say yes. With
    /// `pay`, "you may pay [cost]. If you do, repeat this process": the
    /// repeat is offered as that cost (`Effect::PayOrElse`, 118.12)
    /// instead. Built with `Effect::may_repeat` / `.paying(..)`.
    MayRepeat {
        effect: Box<Effect>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pay: Option<ResolutionCost>,
    },
    /// Rule 702.85b: the actions effects let the controller take "as you
    /// cascade" (`StaticAbility::AsYouCascade` of permanents they control),
    /// each seeing the cards the cascade exiled as `Name::EXILED`.
    AsYouCascade,
    /// What the instruction before it did has this name from here on
    /// (`Objects::Called`, `Amount::Called`). Written `effect.named(..)`,
    /// which puts a `StartNaming` before the instruction.
    Name(Name),
    /// As `Name`, joining what already has that name. Written
    /// `effect.joining(..)`.
    JoinName(Name),
    /// Nothing has been done yet, for the `Effect::Name` that follows.
    StartNaming,
    /// "Those creatures" for objects that no instruction moved or chose:
    /// the ones `what` denotes now have this name from here on (rule
    /// 608.2c).
    Call {
        name: Name,
        what: Objects,
    },
    /// The amount as it is now has this name from here on (`Amount::named`,
    /// rule 608.2h), for later text to use when no instruction counted it
    /// ("for each counter you put on a creature this way, ... from that
    /// creature at the beginning of the next end step").
    CallAmount {
        name: Name,
        amount: Amount,
    },
    /// Engine-internal (rule 603.7c): what a delayed or reflexive triggered
    /// ability knows by name from the resolution that created it.
    Known(Vec<(Name, crate::state::Outcome)>),
    /// Engine-internal: `Objects::LastMoved` is these objects again (what
    /// the cascade exiled, after an action taken as it happened moved
    /// something else, rule 702.85b).
    LastMovedAre(Vec<crate::ids::ObjectId>),
    /// Engine-internal: `player` discards these cards from their hand (those
    /// still in it), named already rather than chosen by them (rule 701.9a:
    /// chosen by another player, or at random, 701.9b). Rule 614.1a: when an
    /// effect lets them put a card discarded by an effect on top of their
    /// library instead (`Instead::MayPutOnTopOfLibrary`), they choose which
    /// first (`EffectChoice::DiscardToLibrary`).
    DiscardChosen {
        player: crate::ids::PlayerId,
        cards: Vec<crate::ids::ObjectId>,
    },
    /// Engine-internal (rule 603.7c): `Objects::LastChosen` is these
    /// objects again: a delayed triggered ability refers to the objects
    /// chosen before it was created ("choose an Equipment ... unattach it
    /// at the beginning of the next end step").
    LastChosenAre(Vec<crate::ids::ObjectId>),
    /// Engine-internal (rules 603.7c, 608.2c): `Objects::Tracked` is these
    /// objects again: a delayed triggered ability refers to the objects
    /// the effect that created it tracked, as a second group beside those
    /// it moved ("return that card ... return the other cards exiled this
    /// way").
    TrackedAre(Vec<crate::ids::ObjectId>),
    /// Engine-internal (rule 603.7c): `Objects::PaidForCost` /
    /// `Objects::ExiledForCost` are these objects again: a delayed
    /// triggered ability refers to the objects that paid the cost of the
    /// ability that created it ("return all cards exiled with this Vehicle",
    /// exiled to pay its cost).
    PaidForCostAre(Vec<crate::ids::ObjectId>),
    /// Engine-internal (rules 603.12 / 603.7c): `Objects::LastSacrificed`
    /// is this object again: a reflexive or delayed triggered ability
    /// refers to the permanent its creator sacrificed ("you may sacrifice
    /// another creature. When you do, ... that creature's power").
    LastSacrificedIs(crate::ids::ObjectId),
    /// Engine-internal (rules 701.27i, 701.27b): the object, which turned
    /// over during this resolution and whose "as this transforms into"
    /// effects have now been applied, has transformed (its `Transformed`
    /// event).
    FinishTransforming(crate::ids::ObjectId),
    /// "Attach [this Aura] to a player" (rules 303.4j, 701.3a), without
    /// targeting. Its number (`Amount::named`: "if you do") is how many
    /// Auras became attached to a player they weren't attached to. Works
    /// where nothing is resolving too (as a permanent transforms, 701.27i).
    /// Built with `Effect::attach_to_a_player` and `attach_to_an_opponent`.
    AttachToPlayer(#[serde(deserialize_with = "player_to_enchant_or_objects")] PlayerToEnchant),
    /// Engine-internal (rules 401.4, 608.2c): several objects each put on
    /// the top or bottom of its owner's library as the owner chooses:
    /// `ask` are the owners still to choose (APNAP order) and their
    /// objects; `top` / `bottom` what they chose so far, in order (the
    /// first of `top` ends up on top, the first of `bottom` highest). Once
    /// everyone has chosen, they all move at once.
    PutIntoLibrariesAsChosen {
        ask: Vec<(PlayerId, Vec<crate::ids::ObjectId>)>,
        top: Vec<crate::ids::ObjectId>,
        bottom: Vec<crate::ids::ObjectId>,
    },
    /// Engine-internal (rule 700.2d): the targets that follow are the
    /// spell's targets from `start`, `len` of them (one chosen mode's), or
    /// with `None` all of them again.
    TargetWindow(Option<(usize, usize)>),
    /// "[Source] deals N damage to [creature]. Excess damage is dealt to
    /// [player] instead" (rules 120.4a, 120.10): each object `to` denotes
    /// is dealt only the damage up to lethal (120.4a: counting damage
    /// already marked; 702.2c: 1 from a deathtouch source; a planeswalker's
    /// loyalty, a battle's defense), and the rest is dealt to the first
    /// player `excess_to` denotes, in the same damage event; that much is
    /// its excess damage (`Amount::excess_named`: "if excess damage would be
    /// dealt this way"). Written with `Effect::damage_with_excess_to`.
    DealDamageWithExcessTo {
        from: Objects,
        to: Objects,
        amount: Amount,
        excess_to: PlayerRef,
    },
    /// `from` (the source, or a creature target) deals damage (rule 120);
    /// excess damage is remembered for `Amount::LastExcessDamage` (120.4b).
    /// When `from` denotes several objects, each deals damage, all at the
    /// same time (one event, rules 120.4a / 603.2c: "up to two target
    /// creatures each deal damage equal to their power"), the amount
    /// computed for each with it as `Objects::DamageSource`.
    DealDamage {
        from: Objects,
        to: DamageTo,
        amount: Amount,
    },
    /// "[From] deals N damage to [that player] or a planeswalker [that
    /// player] controls" (rules 608.2d, 120.1): not a target; the
    /// controller chooses the recipient as it resolves
    /// (`EffectChoice::DamageRecipient`), with no choice when that player
    /// controls no planeswalker.
    DealDamageToPlayerOrPlaneswalker {
        from: Objects,
        player: PlayerRef,
        amount: Amount,
    },
    /// "[From] deals N damage to [one] and M damage to [another]" (rules
    /// 120.3, 608.2): one instruction dealing a different amount to each
    /// recipient, all at the same time (one damage event, 120.4a /
    /// 603.2c), every amount determined before any is dealt (608.2h).
    /// Each part is a recipient and its amount, as in `DealDamage`. Built
    /// with `Effect::damage_at_once`.
    DealDamageAtOnce {
        from: Objects,
        parts: Vec<(DamageTo, Amount)>,
        /// "... and [another source] deals N damage to [recipient]" in the
        /// same instruction (rules 120.3, 120.4a: dealt at the same time
        /// as the rest, every amount determined first, 608.2h; not a
        /// fight, 701.14): each a source, its recipient and its amount.
        /// Built with `Effect::and_deals`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        also: Vec<(Objects, DamageTo, Amount)>,
    },
    /// The two creatures fight (rule 701.14a).
    Fight {
        a: Objects,
        b: Objects,
    },
    /// "Each of [these creatures] fights a different one of [those]" (rule
    /// 701.14a): the controller chooses which fights which as it resolves
    /// (608.2d, `EffectChoice::Fight`), and every fight happens at the same
    /// time. With more of one than of the other, some fight nothing.
    FightDifferentOnes {
        fighters: Objects,
        others: Objects,
    },
    GainLife {
        player: PlayerRef,
        amount: Amount,
    },
    /// "[You and that player] each gain N life" (rules 119.3, 119.9): each
    /// player listed gains it, in one instruction; a player listed more
    /// than once (the damaged player was you) gains it that many times as
    /// one life-gaining event (Angel of Destiny's ruling).
    GainLifeEach {
        players: Vec<PlayerRef>,
        amount: Amount,
    },
    LoseLife {
        player: PlayerRef,
        amount: Amount,
    },
    /// "Draw a card and reveal it": the card is "it" / "that card" for what
    /// follows (`.named(..)`); if the draw is replaced, by one or more draws
    /// too, there is none, and nothing is revealed (rules 121.6c, 614.11b).
    DrawAndReveal {
        player: PlayerRef,
    },
    DrawCards {
        player: PlayerRef,
        count: Amount,
    },
    /// Each referenced player discards `count` cards of their choice, or
    /// their whole hand (rules 701.9a-b); the game pauses for each choice.
    /// The number is computed for each player as they discard ("half the
    /// cards in their hand", with `ThatPlayer` bound by `ForEachPlayer`).
    Discard {
        player: PlayerRef,
        /// (A plain number, as states saved before it was an `Amount`
        /// have it, still reads as `Fixed`.)
        #[serde(default, deserialize_with = "option_amount_or_number")]
        count: Option<Amount>,
    },
    /// "[Player] discards any number of cards" (rule 701.9b: the player
    /// chooses which, none included); the number discarded is
    /// its number (`Amount::named`) ("then draws that many cards").
    DiscardAnyNumber {
        player: PlayerRef,
        /// "Discard up to N cards" (rule 701.9b: the player chooses, from
        /// none to N), N computed as it resolves; `None`: any number.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<Amount>,
    },
    /// Each referenced player discards `count` cards at random (rule 701.9b:
    /// an effect may require a random discard), chosen with the game's
    /// random number generator; the number computed as it resolves ("X
    /// cards at random", rules 107.3, 608.2h). (A plain number, as states
    /// saved before it was an `Amount` have it, still reads as `Fixed`.)
    DiscardAtRandom {
        player: PlayerRef,
        #[serde(deserialize_with = "amount_or_number")]
        count: Amount,
    },
    /// "Discards a creature card at random" (rule 701.9b): `DiscardAtRandom`
    /// among the cards in hand matching the filter only.
    DiscardMatchingAtRandom {
        player: PlayerRef,
        filter: ObjectFilter,
        count: Amount,
    },
    /// Each referenced player sacrifices `count` permanents they control
    /// matching the filter, of their choice (rule 701.21a).
    PlayerSacrifices {
        player: PlayerRef,
        filter: ObjectFilter,
        #[serde(deserialize_with = "amount_or_number")]
        count: Amount,
    },
    /// Sacrifice these permanents (rule 701.21a), no choice involved. Rule
    /// 701.21a: a player can sacrifice only a permanent they control, so
    /// each one is sacrificed only if a player `player` denotes controls
    /// it; `None` is "its controller sacrifices it" (whoever controls it
    /// does). Build it with `Effect::sacrifice(..)` ("sacrifice it": the
    /// controller of the spell or ability), `Effect::sacrifice_by(..)` or
    /// `Effect::its_controller_sacrifices(..)`.
    #[serde(deserialize_with = "saved_sacrifice")]
    Sacrifice {
        what: Objects,
        player: Option<PlayerRef>,
    },
    /// Destroy these permanents (rule 701.8).
    Destroy(Objects),
    /// Exile these objects (rule 701.13); with `until_source_leaves`, they
    /// return when the source leaves the battlefield (610.3).
    Exile {
        what: Objects,
        until_source_leaves: bool,
    },
    /// "Exile [these] until [that permanent] leaves the battlefield" (rule
    /// 610.3): they return when the first permanent `until` denotes leaves
    /// (610.3c: under their owner's control); if it has already left by
    /// the time this happens, they aren't exiled (610.3a). (`Exile`'s
    /// `until_source_leaves` is this with the source.)
    ExileUntilLeaves {
        what: Objects,
        until: Objects,
    },
    /// "Exile [these] until [an opponent becomes the monarch]" (rule 610.3):
    /// they return the next time an event `until` describes happens, whatever
    /// has become of the source by then.
    ExileUntilEvent {
        what: Objects,
        until: crate::event::EventFilter,
    },
    /// Exile these objects face down (rule 406.3): in exile they have no
    /// characteristics (406.3a).
    ExileFaceDown(Objects),
    /// "Shuffle that pile" (rule 406.3): these cards, a pile of face-down
    /// cards, are put in a random order (`state.rng`), so nothing about
    /// their order tells which is which, and nobody may keep looking at
    /// them for having looked before. They're its result (`Objects::named`),
    /// in that order ("then cloak them": one at a time, 701.58e).
    ShufflePile(Objects),
    /// "It becomes plotted" (rule 702.170c): each of these cards that's in
    /// exile becomes a plotted card, which its owner may cast without
    /// paying its mana cost on a later turn (702.170d). Written after the
    /// effect that exiles it ("exile target spell. It becomes plotted":
    /// `BecomePlotted` of its result).
    BecomePlotted(Objects),
    /// "It becomes foretold" (rule 702.143d): each of these cards that's in
    /// exile becomes a foretold card, which its owner may look at, and may
    /// cast for any foretell cost it has after this turn has ended: its own,
    /// and one the effect gives it (`GiveForetellCost`); with neither it
    /// can't be cast this way. Written after the effect that exiles it, as `BecomePlotted`.
    /// Not foretelling it (702.143c: nothing triggers).
    BecomeForetold(Objects),
    /// "Its foretell cost is [cost]" (rule 702.143d): these foretold cards in
    /// exile may be cast for `cost` as well as for any foretell cost of
    /// their own. Written after `BecomeForetold`.
    GiveForetellCost {
        what: Objects,
        cost: crate::ability::KeywordCost,
    },
    /// "Reveal [these cards]" (rule 701.20a): every player sees them until
    /// the effect is complete; 701.20b: they stay where they are.
    Reveal(Objects),
    /// "[Player] looks at [these cards]" ("look at target player's hand",
    /// "look at a card at random in target player's hand", rule 701.20e):
    /// shown only to that player (the first `player` denotes) until the
    /// effect is complete; they stay where they are.
    LookAt {
        what: Objects,
        player: PlayerRef,
    },
    /// "[Player] may look at [these cards] for as long as they remain
    /// exiled" (rules 406.3, 406.3a): cards exiled face down shown to that
    /// player (the first `player` denotes) until they leave the zone they
    /// are in; they stay where they are.
    MayLookWhileExiled {
        what: Objects,
        player: PlayerRef,
    },
    /// Rule 701.65a: airbend these permanents and/or spells: exile them;
    /// each card exiled this way may be cast by its owner for {2} while it
    /// remains exiled (`mechanics::airbend`). Later instructions find the
    /// exiled cards as the last moved objects.
    Airbend(Objects),
    /// "Exile target spell", its card remembering the spell it was for
    /// `PutOnStackAsRememberedSpell` (rule 707.10,
    /// `mechanics::remembered_spell`): the cards in exile are its result
    /// (`Objects::named`). A copy of a spell just ceases to exist.
    ExileRememberingSpell(Objects),
    /// "[Player] puts [the card] onto the stack as a copy of the original
    /// spell" (rules 707.10, 400.7): the spell the card in exile was when
    /// `ExileRememberingSpell` exiled it, with every choice made for it. It
    /// isn't cast.
    PutOnStackAsRememberedSpell {
        card: Objects,
        player: PlayerRef,
    },
    /// Rules 702.185a-b: warp's delayed triggered ability: exile these
    /// permanents; each card exiled this way becomes a warped card its
    /// owner may cast after this turn (`mechanics::warp`).
    WarpExile(Objects),
    /// Put these cards into their owners' graveyards (rule 400.3), from
    /// wherever they are.
    PutIntoGraveyard(Objects),
    /// Exile these objects "with" the source (rule 701.13), for the
    /// source's linked ability that refers to "the exiled card" (rules
    /// 607.1, 607.2a, `Objects::ExiledWithThis`). Unlike
    /// `Exile { until_source_leaves }` nothing returns them by itself.
    ExileWithSource(Objects),
    /// Exile these objects face down "with" the source (rules 406.3,
    /// 607.2a): nobody may look at them (406.3a: no characteristics), and
    /// the source's linked ability finds them as "the cards exiled with
    /// [this]" (`Objects::ExiledWithThis`). Unlike hideaway (702.75a) its
    /// controller may not look at them either.
    ExileFaceDownWithSource(Objects),
    /// "[These creatures are / enter] attacking" (rule 508.4): each becomes
    /// an attacking creature, attacking what its controller chooses among
    /// the defending player and the planeswalkers they control. Such a
    /// creature never "attacked" (no attack triggers, 508.3a) and ignores
    /// attack requirements and restrictions (508.4c).
    PutIntoCombatAttacking(Objects),
    /// "[These creatures are / enter] blocking [that creature]" (rule
    /// 509.4): each becomes a blocking creature blocking the first object
    /// `attacker` denotes. It never "blocked" (509.4) and ignores block
    /// requirements and restrictions (509.4b).
    PutIntoCombatBlocking {
        what: Objects,
        attacker: Objects,
    },
    /// "You may reveal a [filter] card you own from outside the game and put
    /// it into your hand" / "you may put a card you own from outside the
    /// game on top of your library" (rule 400.11b): the card comes into the
    /// game in `to`, `CardDestination::Hand` or `TopOfLibrary` (the only
    /// destinations; written with `Effect::from_outside_game_to_hand` /
    /// `from_outside_game_to_library_top`).
    /// With `or_choose`, "... or choose a [filter] card [you own in exile]"
    /// (rules 400.11b, 406.3): the objects matching it are candidates too
    /// (`.or_choose(..)`). With `count` more than 1, "up to N cards",
    /// one at a time, until N or the player stops (`.up_to_cards(n)`).
    #[serde(alias = "FromOutsideGameToHand")]
    FromOutsideGame {
        filter: ObjectFilter,
        #[serde(default = "CardDestination::hand")]
        to: CardDestination,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        or_choose: Option<ObjectFilter>,
        #[serde(default = "one_card", skip_serializing_if = "is_one_card")]
        count: u32,
    },
    /// "[You] learn" (rule 701.48a; `mechanics::learn`): a replaceable
    /// event ("if you would learn", 614.1a, `ProposedEvent::Learn`)
    /// that, unreplaced, is "you may discard a card; if you do, draw a
    /// card; if you didn't, you may put a Lesson card you own from outside
    /// the game into your hand". Write it with `Effect::learn()`.
    Learn,
    /// "You may reveal exactly `count` cards you own with different names
    /// from outside the game. [`chooser`] chooses one of them. You put that
    /// card into your hand" (rule 400.11b: it's brought into the game).
    RevealFromOutsideGame {
        count: u32,
        chooser: PlayerRef,
    },
    /// "Search your library and/or outside the game for exactly `count`
    /// [filter] cards you own [with different names], then reveal those
    /// cards. [`chooser`] chooses `to_hand` of them. Put the chosen cards
    /// into your hand and shuffle the rest into your library" (rules
    /// 701.23a, 400.11b: cards from outside the game are brought in; 608.2d:
    /// the chooser chooses as it resolves; 701.24a). The controller finds
    /// the cards one at a time (`EffectChoice::SearchWithOutsideGame`), or
    /// none; the library is searched and shuffled either way. With
    /// `graveyard`, the controller's graveyard is searched too; without
    /// `library`, the library isn't searched (nor shuffled): "search your
    /// library, graveyard, and/or outside the game ... If you search your
    /// library this way, shuffle" is a choice between the two
    /// (`Effect::search_library_graveyard_and_or_outside_game`). Builder
    /// `Effect::search_library_and_outside_game`.
    SearchLibraryAndOutsideGame {
        filter: ObjectFilter,
        count: u32,
        different_names: bool,
        chooser: PlayerRef,
        to_hand: u32,
        #[serde(default = "yes", skip_serializing_if = "is_yes")]
        library: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        graveyard: bool,
    },
    /// Counter the target spell or ability (rule 701.6). Rule 400.7j: the
    /// card the countered spell becomes is its result (`Objects::named`) for later
    /// instructions (the target stays the spell as it last existed).
    Counter {
        #[serde(deserialize_with = "object_or_saved_target")]
        target: Objects,
        /// "If a [filter] spell is countered this way, exile it instead of
        /// putting it into its owner's graveyard" (rules 614.1a, 701.6a),
        /// judged by the spell as it's countered.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        exile_instead: Option<ObjectFilter>,
    },
    /// "Counter target spell. If [a `spells`] spell is countered this way,
    /// put [it] [`to`] instead of into its owner's graveyard" (rules 701.6a,
    /// 614.1a: a replacement of where the countered card goes, judged by the
    /// spell as it's countered). Otherwise as `Counter`.
    CounterInstead {
        target: usize,
        spells: ObjectFilter,
        to: CounteredDestination,
    },
    /// "Counter all [filter] spells and all abilities [who] control[s]"
    /// (rule 701.6a: each is removed from the stack; a countered spell goes
    /// to its owner's graveyard). `spells` is matched against each spell on
    /// the stack (none when `None`), `abilities` names whose activated and
    /// triggered abilities are countered (none when `None`), relative to
    /// this effect's controller. "Can't be countered" ones stay (101.2).
    /// Its number (`Amount::named`) is how many were countered ("for each spell and
    /// ability countered this way"). With `unless_pays`, "for each [of
    /// them], counter it unless its controller pays [cost]" (rules 118.12,
    /// 101.4): each controller, in APNAP order, decides for each of theirs
    /// whether to pay, then every one not paid for is countered at the same
    /// time. Built with `Effect::counter_all(..)`, then `.unless_pays(..)`.
    CounterAll {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spells: Option<ObjectFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        abilities: Option<crate::ability::Who>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        unless_pays: Option<ResolutionCost>,
    },
    /// Engine-internal (`CounterAll::unless_pays`): the spell or ability
    /// with this id (`StackEntry::ability_id` for an ability) wasn't paid
    /// for; it's countered with the others at the end (`CounterUnpaid`).
    MarkUnpaid(ObjectId),
    /// Engine-internal (`CounterAll::unless_pays`): counter, at the same
    /// time, every spell and ability marked unpaid during this resolution
    /// (rule 701.6a).
    CounterUnpaid,
    /// "Exile [that spell's card] [with N kind counters on it] instead of
    /// putting it into your graveyard as it resolves" (rules 608.2n,
    /// 614.1a): a replacement effect on these instant and sorcery spells,
    /// applying only as each finishes resolving (not if it's countered or
    /// leaves the stack otherwise); the card enters exile with the
    /// counters (122.1).
    ExileAsItResolves {
        spells: Objects,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        counters: Vec<(CounterKind, u32)>,
        /// "If you do, it becomes plotted" (rule 702.170c): the card exiled
        /// this way becomes plotted.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        plotted: bool,
        /// "If you do, [effect]" (rules 608.2n, 603.7): done for this
        /// effect's controller once the card is exiled this way, with the
        /// card as `Name::EXILED` ("return it to your hand at the
        /// beginning of the next end step": an `Effect::Delayed`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        if_you_do: Option<Box<Effect>>,
        /// "You may exile that spell instead ...": this effect's controller
        /// is asked as the spell finishes resolving.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
    },
    /// "[These cards] gain suspend" (rule 702.62a): each card in exile that
    /// doesn't have suspend gains it, with its triggered abilities, for as
    /// long as it stays there (`Effect::gain_suspend`, `mechanics::suspend`).
    GainSuspend(Objects),
    /// "All damage [already] dealt to [these permanents] is healed" (701.69a): the
    /// damage marked on them (rule 120.6: marked until the cleanup step or
    /// until an effect removes it) is removed.
    RemoveMarkedDamage(Objects),
    /// Tap / untap these permanents (rules 701.26a-b).
    Tap(Objects),
    Untap(Objects),
    /// "Simultaneously untap [these permanents] and tap [those]" (rules
    /// 701.26a-b): both are named, and whether each can untap is judged,
    /// before any of them changes.
    TapAndUntap {
        tap: Objects,
        untap: Objects,
    },
    /// Rules 709.5f-g: unlock or lock doors of these Rooms ("unlock a
    /// locked door of target Room", "lock or unlock a door of target Room
    /// you control"). With more than one door to choose from, the
    /// resolving player chooses (608.2d, as a `ChoiceOf` over the doors).
    /// Builders `Effect::unlock_door`, `Effect::lock_or_unlock_door`
    /// (`mechanics::room`).
    ChangeDoor {
        what: Objects,
        change: DoorChange,
    },
    /// "Untap up to N [filter]" (the controller chooses).
    UntapUpTo {
        filter: ObjectFilter,
        max: u32,
    },
    /// "Simultaneously [with] and [enter]" ("simultaneously sacrifices the
    /// artifact and returns the artifact card to the battlefield"): what
    /// `enter` puts onto the battlefield enters as `with` happens. Its
    /// choices as it enters are made with what `with` moves still in place
    /// (rule 614.12), and neither sees the other's event from the
    /// battlefield (603.6a, 603.10a). `with` must not ask for choices.
    AsOthersEnter {
        enter: Box<Effect>,
        with: Box<Effect>,
    },
    /// The end of an `AsOthersEnter`: what entered has now entered, and its
    /// "enters" abilities trigger.
    FinishEntering,
    /// Return these objects to their owners' hands (from the battlefield, a
    /// graveyard or exile).
    ReturnToHand(Objects),
    /// Put (return) these objects into the command zone (rules 408, 903.9:
    /// "return it to the command zone"). A card's abilities function there
    /// only if they say so (113.6b).
    PutIntoCommandZone(Objects),
    /// Put these cards onto the battlefield (rule 608.3-style entry) under
    /// the controller's control, or their owner's (`owner_controls`),
    /// tapped and/or with counters computed before they move.
    PutOntoBattlefield {
        what: Objects,
        owner_controls: bool,
        tapped: bool,
        /// "With [N] [kind] counters [and M [kind] counters] on it" (rule
        /// 122.6a): each kind and its number, computed before they move
        /// (608.2h). Saves from when it held one optional pair (`null` or
        /// `[kind, amount]`) still load.
        #[serde(
            default,
            deserialize_with = "entry_counters",
            skip_serializing_if = "Vec::is_empty"
        )]
        counters: Vec<(CounterKind, Amount)>,
        /// "Under [player]'s control" (rule 110.2a: the effect states
        /// otherwise): the first player this refers to controls them; it
        /// takes precedence over `owner_controls`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        under: Option<PlayerRef>,
        /// "Attached to [object]" (rule 303.4f: the effect specifies what
        /// an Aura will enchant; 301.5c for an Equipment): the first object
        /// this denotes. An Aura that can't legally enchant it stays where
        /// it is (303.4i). For an Aura, `Objects::Matching(filter)` is
        /// "attached to a [filter]": one of those its controller chooses as
        /// it enters (303.4f), each Aura choosing separately; with none it
        /// can enchant, it stays where it is (303.4g).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attached_to: Option<Objects>,
    },
    /// Rule 712.11a: "return [these cards] to the battlefield transformed
    /// under your control": each double-faced card enters with its back
    /// face up; any other card stays where it is.
    PutOntoBattlefieldTransformed(Objects),
    /// Rule 712.11a: "return [these cards] to the battlefield transformed
    /// under [player]'s control" ("under her owner's control":
    /// `PlayerRef::OwnerOfThis`): `PutOntoBattlefieldTransformed` with the
    /// first player `under` denotes as their controller. `counters`: "with
    /// [N] [kind] counters on it" (rule 122.6a: it enters with them), as for
    /// `PutOntoBattlefield`; `tapped`: "return it ... tapped and
    /// transformed" (rule 110.5b: it enters tapped, it never becomes
    /// tapped). Built with `Effect::put_onto_battlefield_transformed`
    /// (`.tapped()`).
    PutOntoBattlefieldTransformedUnder {
        what: Objects,
        under: PlayerRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        counters: Option<(CounterKind, Amount)>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tapped: bool,
        /// Rule 303.4f: "attached to [object / player]": what the Aura or
        /// Equipment enters attached to (`.attached_to(..)`,
        /// `.attached_to_player(..)`); an Aura that can't legally be attached
        /// to it stays where it is (303.4i).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attached_to: Option<EntersAttachedTo>,
    },
    /// Rules 303.4f / 702.5d: "put [these Aura cards] onto the battlefield
    /// attached to [player]" under the effect's controller's control: each
    /// enters enchanting the first player `player` denotes; one that can't
    /// legally enchant that player (or that isn't an Aura with "enchant
    /// player") stays where it is (303.4i). Built with
    /// `Effect::put_onto_battlefield_attached_to_player`.
    PutOntoBattlefieldAttachedToPlayer {
        what: Objects,
        player: PlayerRef,
    },
    /// Rule 702.167c: `materials` (the cards a craft ability exiled to pay
    /// its cost, `Objects::ExiledForCost`) are "the exiled cards used to
    /// craft" each permanent `crafted` denotes (the permanent the craft
    /// ability just put onto the battlefield), which
    /// its abilities refer to with `ObjectFilter::used_to_craft_it`. Only
    /// cards still in exile are recorded (a token used as a material has
    /// ceased to exist, 111.7). Built into the craft ability's form
    /// (`mechanics::craft`).
    UsedToCraft {
        materials: Objects,
        crafted: Objects,
    },
    /// Rule 607.2a: "exile it. If you do, create a token ... with 'When
    /// this token leaves the battlefield, return the exiled card ...'": the
    /// `cards` this effect exiled (those still in exile) become exiled with
    /// the first object `with` denotes, its linked abilities' "exiled card"
    /// (`Objects::ExiledWithThis`). Written with `Effect::exiled_with`.
    ExiledWith {
        cards: Objects,
        with: Objects,
    },
    /// Rules 701.40a / 701.58a: "manifest" / "cloak" [these cards]: each is
    /// turned face down and put onto the battlefield under the effect's
    /// controller's control (or `under`'s), one at a time (701.40e, 701.58e), as a 2/2
    /// face-down creature (`face_down`: which, `mechanics::face_down`). "Put
    /// [these cards] onto the battlefield face down" is the same for the
    /// other kinds, which enter at the same time (603.6a). A
    /// card that can't enter stays where it was, face up (701.40f,
    /// 701.58f). The permanents are its result (`Objects::named`) ("then put a
    /// +1/+1 counter on it").
    PutOntoBattlefieldFaceDown {
        what: Objects,
        face_down: crate::mechanics::face_down::FaceDown,
        /// "Under [player]'s control" (rule 110.2a: the effect says so),
        /// the first player it denotes; `None`: the effect's controller.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        under: Option<PlayerRef>,
        /// "Face down and tapped" (rule 110.5b).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tapped: bool,
    },
    /// Rule 701.62a: "[player] manifests dread [N times]": each time, the
    /// player looks at the top two cards of their library, manifests one
    /// of them (under their control, 701.40a) and puts the rest into their
    /// graveyard; `times` is computed as it begins (608.2h). Rule 701.62b:
    /// each time fires `GameEvent::ManifestedDread` once the process is
    /// complete, even if parts of it were impossible.
    /// Its result (`Objects::named`) is every permanent manifested this way ("then
    /// put X +1/+1 counters on each of those creatures"). Built with
    /// `Effect::manifest_dread()` and its siblings (`mechanics::manifest`).
    ManifestDread {
        player: PlayerRef,
        times: Amount,
    },
    /// Engine-internal (rules 701.62a-b): `player`'s manifest dread in
    /// progress: `remaining` more after the current one, `manifested` the
    /// permanents manifested so far; `began` is where the current one's
    /// events begin in this turn's history (`None` before it looks).
    ManifestingDread {
        player: PlayerId,
        remaining: u32,
        manifested: Vec<crate::ids::ObjectId>,
        began: Option<usize>,
    },
    /// Rule 708.8: "turn [these face-down permanents] face up" by an
    /// effect: no cost is paid; their copiable values revert and they
    /// don't enter again (`GameEvent::TurnedFaceUp`). One that can't be
    /// turned face up stays face down (708.7, 101.2). The permanents turned
    /// face up are its result (`Objects::named`). A card exiled face down turned
    /// face up (rule 406.3) stays in exile, the same object, with its
    /// characteristics again (it's in that result too, face-up ones among
    /// them: "turn all cards exiled with [this] face up. Counter all spells
    /// with those names").
    TurnFaceUp(Objects),
    /// "Turn [these permanents] face down" (rules 708.2a-b, 613.7f): each
    /// face-up one becomes a 2/2 face-down creature with no text, name,
    /// subtypes or mana cost, with a new timestamp; one already face down
    /// is unaffected. It can be turned face up only for a morph or disguise
    /// cost of its own (702.37e: `FaceDown::Stated`). The permanents turned
    /// face down are its result (`Objects::named`).
    TurnFaceDown(Objects),
    /// "Turn [these permanents] face down. They're 2/2 Horror creatures"
    /// (rule 708.2: the listed characteristics are the ones they have, and
    /// their copiable values): as `TurnFaceDown`, with those
    /// (`FaceDown::stated`).
    TurnFaceDownAs {
        what: Objects,
        face_down: crate::mechanics::face_down::FaceDown,
    },
    /// Rule 701.27a: transform these permanents (turn each over to its
    /// other face). Rule 701.27g: an ability transforming its own source
    /// does nothing if the source transformed after the ability was put on
    /// the stack.
    Transform(Objects),
    /// Rule 701.28a: "convert [them]": `Transform` in every way
    /// (701.28a-g), worded as the card has it. What converted goes by the
    /// instruction's name ("if you do").
    Convert(Objects),
    /// "Flip [this permanent]" (rule 710.4: one way; `mechanics::flip`).
    Flip(Objects),
    /// "Return [this card] to the battlefield flipped" (rules 110.5b,
    /// 110.2a: under the control of the player told to).
    PutOntoBattlefieldFlipped(Objects),
    /// Rule 702.149a: training's effect, "put a +1/+1 counter on this
    /// creature"; 702.149c: if counters were put on it, it trained
    /// (`GameEvent::Trained`). Written by `Ability::training()`.
    Train(Objects),
    /// Rule 702.134a: mentor's effect, "put a +1/+1 counter on target
    /// attacking creature with lesser power"; 702.134c: as the ability
    /// resolves, its source mentors that creature (`GameEvent::Mentored`),
    /// whether or not the counter could be put. Written by
    /// `Ability::mentor()`.
    Mentor(Objects),
    /// Rule 702.100a: evolve's effect, "put a +1/+1 counter on this
    /// creature"; 702.100d: if counters were put on it, it evolved
    /// (`GameEvent::Evolved`). Written by `Ability::evolve()`.
    Evolve(Objects),
    /// Ascend on an instant or sorcery spell (rule 702.131a), a spell
    /// ability: "If you control ten or more permanents and you don't have
    /// the city's blessing, you get the city's blessing for the rest of the
    /// game", for the effect's controller as it resolves. Written first in
    /// the spell's effects by `Effect::ascend()`.
    Ascend,
    /// Rule 702.110b: the exploit ability's sacrifice was made: the source
    /// exploited the creature just sacrificed (`GameEvent::Exploited`).
    /// Written by `Ability::exploit()`.
    Exploited,
    /// Rules 701.42a / 713.1a: "exile [this] and `partner`, then meld them
    /// into [their combined back face]": both are exiled from the
    /// battlefield, then put onto the battlefield under the controller's
    /// control as one melded permanent (713.6), tapped if `tapped`
    /// (110.5b), which becomes its result (`Objects::named`). Rules 701.42b-c: if
    /// they aren't the two cards of one meld pair, they stay in exile.
    /// Built with `Effect::meld_with` (`crate::mechanics::meld`).
    Meld {
        partner: Objects,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tapped: bool,
    },
    /// Put these cards into their owners' libraries.
    PutIntoLibrary {
        what: Objects,
        position: LibraryPosition,
    },
    /// Rule 608.2c: later text of the instruction refers back to these
    /// objects after other instructions have moved or chosen something else
    /// ("exile the top card ... Then you may sacrifice a creature. If you
    /// do, you may play the exiled card"): they become `Objects::Tracked`
    /// (and `Predicate::Last(LastObjects::Tracked)`) for the rest of this
    /// resolution, replacing what was tracked. It moves nothing. Only games
    /// saved before results had names hold it: a card writes
    /// `Effect::call`.
    TrackObjects(Objects),
    /// These creatures get +X/+Y until end of turn (layer 7c, 613.4c). The
    /// amounts are computed once, as it begins (608.2h), for each creature
    /// where they name `Objects::Affected` ("its power").
    Pump {
        what: Objects,
        power: Amount,
        toughness: Amount,
    },
    /// A continuous effect on these objects (rule 611.2): an ability gained,
    /// a combat restriction, a characteristic change, ...
    Continuous {
        what: Objects,
        kind: crate::state::ContinuousEffectKind,
        until_end_of_turn: bool,
    },
    /// These cards gain flashback until end of turn with their mana cost as
    /// the flashback cost (702.34a).
    GainFlashbackForManaCost {
        what: Objects,
    },
    /// The player gains control of these permanents (613.1b), until end of
    /// turn or permanently.
    GainControl {
        what: Objects,
        player: PlayerRef,
        until_end_of_turn: bool,
    },
    /// Add mana (rule 106), with the trimmings of rule 106.6: a spending
    /// restriction, an effect on what it's spent on, or persistence through
    /// steps and phases.
    ProduceMana {
        mana: ManaProduce,
        restriction: Option<crate::mana::ManaRestriction>,
        rider: Option<crate::mana::ManaRider>,
        persistent: bool,
    },
    /// Create tokens under the referenced players' control (rule 111).
    CreateTokens {
        player: PlayerRef,
        token: Box<CardDefinition>,
        count: Amount,
        tapped: bool,
        /// "A token that enters with N [kind] counters on it" (rules
        /// 122.6a, 701.53a): each kind and its number, computed as the
        /// effect resolves (608.2h); they're put on it as it enters, so
        /// replacement effects on counters modify them (614.1c). Write it
        /// with `Effect::entering_with_counters`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        counters: Vec<(CounterKind, Amount)>,
        /// "Create a [Role] token attached to [object]" (rules 303.4f,
        /// 303.7): `count` tokens for each object this denotes, each
        /// entering attached to it, all created at once (111.1). Rule
        /// 303.4i: an Aura token whose object is gone, isn't on the
        /// battlefield or can't legally be enchanted by it isn't created.
        /// Built with `Effect::create_tokens(..).attached_to(on)`, or, for a
        /// player it enchants (702.5d), `.attached_to_player(who)`.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "attached_to_or_objects"
        )]
        attached_to: Option<EntersAttachedTo>,
    },
    /// "Create an [A] token, a [B] token, and a [C] token": one instruction,
    /// so all of them are created at once (rules 111.1, 701.7a): each sees
    /// the others enter, and what replaces the creation of tokens applies to
    /// the whole of it ("those tokens plus a Frog": one Frog). Each part is
    /// an effect that creates tokens, for whichever player; it may be
    /// `.named(..)`, and naming the whole names all of them. "Create an [A]
    /// token, then create ..." is two instructions, not this. Built with
    /// `Effect::create_together`.
    CreateTogether(Vec<Effect>),
    /// "Create a [card name] token" (rule 111.11): a token whose
    /// characteristics are those of the card with that name in the Oracle
    /// card reference, when the name isn't a predefined token's.
    CreateNamedToken {
        player: PlayerRef,
        card: crate::card::OracleId,
        count: Amount,
    },
    /// "Create [a token] with ... all triggered abilities of the exiled
    /// cards" (rule 111.4): under the controller's control, with the
    /// triggered abilities of the cards each of `of` denotes, as those cards
    /// are now, among its copiable values (707.2).
    CreateTokenWithTriggeredAbilitiesOf {
        token: Box<CardDefinition>,
        of: Vec<Objects>,
    },
    /// Create `count` X/X tokens, X computed as the effect resolves: the
    /// effect creating a token defines its characteristics (rule 111.4).
    /// With `toughness`, `size` is the power alone ("its power is equal to
    /// that creature's power and its toughness is equal to that creature's
    /// toughness"); both may then be negative (107.1b). Write it with
    /// `Effect::sized_tokens` / `sized_tokens_for`.
    CreateSizedTokens {
        /// Rule 111.2: who creates them, and so owns them ("the exiled
        /// card's owner creates an X/X Spirit"); each player this denotes
        /// creates `count`.
        #[serde(default = "PlayerRef::controller")]
        player: PlayerRef,
        token: Box<CardDefinition>,
        count: Amount,
        size: Amount,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        toughness: Option<Amount>,
        /// "Of the chosen color and type" (rules 607.2d, 111.4): the color
        /// and creature type chosen as the source entered are the token's,
        /// and the type its name. Written with
        /// `Effect::sized_tokens_of_chosen_color_and_type`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        of_chosen_color_and_type: bool,
        /// "Create a tapped X/X [token]" (rule 110.5b: it enters tapped);
        /// "tapped and attacking" adds `PutIntoCombatAttacking` on
        /// its result (`Objects::named`) (508.4). Write it with `Effect::tapped`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tapped: bool,
    },
    /// "[It] endures N" (rule 701.63a): the permanent's controller creates
    /// an N/N white Spirit creature token unless they put N +1/+1 counters
    /// on it, choosing as it resolves; N is computed then (608.2h). A
    /// permanent no longer on the battlefield can't get counters, so its
    /// controller as it last existed (113.7a) creates the token. Rule
    /// 701.63b: endure 0 (or less) does nothing. Built with
    /// `Effect::endure` (`mechanics::endure`).
    Endure {
        what: Objects,
        n: Amount,
    },
    /// "The next [filter] spell you cast this turn [has ability]" (rule
    /// 611.2f: it begins to apply as that spell is put on the stack,
    /// 601.2a).
    NextSpellThisTurn {
        spells: ObjectFilter,
        ability: Box<crate::ability::Ability>,
    },
    /// Create `count` tokens that are copies of these objects (rules 707.2,
    /// 111.5), with `extra` abilities and subtypes ("except it has haste").
    CreateTokenCopies {
        of: Objects,
        count: Amount,
        extra: Vec<crate::ability::Ability>,
        extra_subtypes: Vec<String>,
        /// Who creates them ("target player creates a token that's a copy
        /// of ..."): the controller when `None`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        player: Option<PlayerRef>,
        /// Rule 707.9b: the copy effect's exceptions ("except it's a 0/0
        /// Fractal creature in addition to its other types").
        #[serde(default)]
        except: crate::ability::CopyExceptions,
        /// "Create a tapped [and attacking] token that's a copy of ..."
        /// (rule 110.5b: the effect says it enters tapped, so it never
        /// "becomes tapped"); attacking is `PutIntoCombatAttacking` on
        /// its result (`Objects::named`) afterwards (508.4).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tapped: bool,
        /// "Create a token that's a copy of [it] attached to [object]"
        /// (rule 303.4f), as `CreateTokens::attached_to`. Rules 303.4i /
        /// 301.5e: a copy of an Aura that can't be attached to it isn't
        /// created, one of an Equipment enters unattached.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attached_to: Option<Objects>,
    },
    /// Put counters on these objects (rule 122.6).
    PutCounters {
        on: Objects,
        counter: CounterKind,
        /// Computed for each object in turn, before any counter is put
        /// (608.2h), with that object as `Objects::Affected` ("put a number
        /// of +1/+1 counters on that creature equal to the difference").
        count: Amount,
    },
    /// "Put its counters on [objects]": the same number of each kind of
    /// counter the first object `from` denotes had, as it last existed
    /// (rule 122.8, when that object has left the battlefield).
    PutItsCounters {
        from: Objects,
        on: Objects,
    },
    /// "Put the same number and kind of counters on [objects]" (rule
    /// 122.6): as many of each kind as the events the ability triggered on
    /// put on what it's about ("whenever you put one or more counters on
    /// another creature", `Trigger::OneOrMoreOnEach`).
    PutThoseCounters {
        on: Objects,
    },
    /// "Move all [kind] counters from [from] onto [to]" (rule 122.5): each
    /// counter is removed from one object and put on the other; a counter
    /// that can't be moved (the same object, or one that can't have
    /// counters put on it) stays where it is. With no `counter`, "move a
    /// counter" of any kind: from the first object `from` denotes, of a
    /// kind its controller (the ability's) chooses as it resolves among
    /// those that can move (`EffectChoice::CounterKind` with `moving`;
    /// nothing to choose with one kind, and nothing moves with none).
    MoveCounters {
        from: Objects,
        to: Objects,
        counter: Option<CounterKind>,
        /// "Move N [kind] counters": at most N from each (as many as it
        /// has, if fewer); `None` moves all of them.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        count: Option<Amount>,
    },
    /// Remove counters from these objects (rule 122.1): `count` of them
    /// ("that many": an `Amount`, computed as this resolves), or all of that
    /// kind an object has if fewer; its number (`Amount::named`) is the number
    /// removed, for "if you do" / "when you do". (A plain number, as states
    /// saved before it was an `Amount` have it, still reads as `Fixed`.)
    RemoveCounters {
        from: Objects,
        counter: CounterKind,
        #[serde(deserialize_with = "amount_or_number")]
        count: Amount,
    },
    /// "Remove up to N counters from [these objects]" (rule 122.1): of any
    /// kinds, as the controller chooses while this resolves (608.2d);
    /// its number (`Amount::named`) is the number removed. `Objects::Target(i)`
    /// naming a player ("target creature or opponent") removes that
    /// player's counters, which are poison counters (122.1f). `max` is
    /// computed as it resolves ("up to X", 107.3a); written with
    /// `Effect::remove_up_to_counters`. (Saved before it took an amount,
    /// `max` was a number.)
    RemoveUpToCounters {
        from: Objects,
        #[serde(deserialize_with = "crate::effect::amount_or_number")]
        max: Amount,
    },
    /// "Remove [N] counter(s) from [object]", of any kinds (rule 122.1):
    /// exactly N from the first object `from` denotes, or all it has if
    /// fewer; which kinds is the controller's choice as this resolves
    /// (608.2d) when it matters. Its number (`Amount::named`) is the number removed
    /// ("if you do", "when you do", "that many").
    RemoveCountersOfAnyKind {
        from: Objects,
        count: Amount,
    },
    /// "Remove any number of [kind] counters from among [these objects]"
    /// (rules 122.1, 608.2d), of any kinds when `counter` is `None`: the
    /// controller chooses, object by object (those `from` denotes with such
    /// counters, determined as it begins) and for each kind on it, how many
    /// to remove (`EffectChoice::RemoveCounters`); its number
    /// (`Amount::named`) is the total removed ("if you do", "twice that
    /// many", "the number of counters removed this way"). Zero is a choice,
    /// so "you may" needs no `Optional` around it. With `count`, "remove N
    /// [kind] counters from among [these objects]": that many in all,
    /// several from one object if they like, or all there are if fewer
    /// (609.3); only what's a choice is asked. With `max`, "up to N [kind]
    /// counters from among" them: no more than that in all. Written with
    /// `Effect::remove_counters_from_among(..)`,
    /// `Effect::remove_n_counters_from_among(..)` and
    /// `Effect::remove_up_to_counters_from_among(..)`.
    RemoveCountersFromAmong {
        from: Objects,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        counter: Option<CounterKind>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        count: Option<Amount>,
        /// The most that may be removed in all.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<Amount>,
    },
    /// Engine-internal: the rest of a `RemoveCountersFromAmong`: the
    /// objects still to ask about and the counters removed so far (`asked`:
    /// the last answer's count is to be added first), of the `count` to
    /// remove in all if it's a number.
    RemoveCountersFromAmongNext {
        remaining: Vec<ObjectId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        counter: Option<CounterKind>,
        /// The kind last asked about on the first of `remaining`: its kinds
        /// after this one are still to ask about.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<CounterKind>,
        removed: u32,
        /// The most that may be removed in all.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<u32>,
        asked: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        count: Option<u32>,
    },
    /// "Remove all counters from [these objects]" (rule 122.1): every
    /// counter of every kind; its number (`Amount::named`) is how many.
    RemoveAllCounters(Objects),
    /// Double the counters of a kind (or every kind) on these objects
    /// (rule 701.10e).
    DoubleCounters {
        on: Objects,
        counter: Option<CounterKind>,
    },
    /// Scry N (rule 701.22a): the controller chooses which of the top N
    /// cards go to the bottom; N computed as it resolves ("scry X", rule
    /// 608.2h). (A plain number, as states saved before it was an `Amount`
    /// have it, still reads as `Fixed`.)
    Scry(#[serde(deserialize_with = "amount_or_number")] Amount),
    /// Fateseal N (rules 701.29, 701.29a): the controller looks at the top N cards
    /// of `library`'s owner's library (each player `player` names) and puts
    /// any number of them on the bottom of that library, the rest on top;
    /// the scry choice on another player's library
    /// (`EffectChoice::Fateseal`). `Effect::fateseal`.
    Fateseal {
        amount: Amount,
        library: PlayerRef,
    },
    /// Surveil N (rule 701.25a): the controller chooses which of the top N
    /// cards go to the graveyard; N computed as it resolves ("surveil X",
    /// rule 608.2h). (A plain number, as states saved before it was an
    /// `Amount` have it, still reads as `Fixed`.)
    Surveil(#[serde(deserialize_with = "amount_or_number")] Amount),
    /// Adapt N (rule 701.46a): "if this permanent has no +1/+1 counters on
    /// it, put N +1/+1 counters on it", as though it had none when an
    /// effect says so (`Effect::NextAdaptIgnoresCounters`). Written with
    /// `Effect::adapt(n)`.
    Adapt(u32),
    /// "The next time [these creatures] adapt this turn, [each] adapts as
    /// though it had no +1/+1 counters on it" (rules 701.46a, 611.2a: used
    /// up by that adapt; `GameObject::adapts_as_though_no_counters`).
    NextAdaptIgnoresCounters(Objects),
    /// Each referenced player mills `count` cards (rule 701.17a).
    Mill {
        player: PlayerRef,
        count: Amount,
    },
    /// Look at, reveal or search a set of cards and choose some of them to
    /// move somewhere (rules 701.20 reveal, 701.23 search, 401.5 looking at
    /// the top of a library). `chooser` picks; `rest` says where the
    /// unchosen cards of the looked-at set go. The chooser alone sees the
    /// cards: "reveal the top five cards" is an `Effect::Reveal` before it.
    /// A chosen card of a stated quality that goes to a hand or library is
    /// revealed on the way (701.20a: "you may reveal a creature card from
    /// among them and put it into your hand"); one that stays for later
    /// instructions (`Stay`) only by an `Effect::Reveal` of them.
    ChooseCards {
        chooser: PlayerRef,
        from: CardSource,
        filter: ObjectFilter,
        min: u32,
        max: u32,
        destination: CardDestination,
        rest: RestDestination,
        /// Requirements on the chosen cards as a whole (rule 608.2d: "up to
        /// two creature cards with total mana value 6 or less").
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        together: Vec<crate::target::Together>,
    },
    /// "Search your library for [up to] N [filter] cards [with different
    /// names], put them [destination], then shuffle" (rules 701.23a,
    /// 701.24a), N computed as it resolves ("up to that many", "up to X",
    /// rule 608.2h). A search for cards with a stated quality may find
    /// fewer (701.23b); one simply for a number of cards (a filter of the
    /// library alone: "search your library for two cards") must find that
    /// many, or as many as there are (701.23d) — "up to N cards" with no
    /// quality is `Effect::ChooseCards` with `min: 0`. `together` are requirements on the found cards as a
    /// whole: `Together::DifferentNames` (rule 201.2c: no two share a
    /// name), `Together::EachMatchesADifferent` ("a black card, a green
    /// card, and a blue card", rule 701.23h: one search, each card found
    /// fills a different description).
    Search {
        filter: ObjectFilter,
        max: Amount,
        /// (States saved when this was `different_names: bool` read
        /// `true` as `[DifferentNames]`.)
        #[serde(
            default,
            alias = "different_names",
            deserialize_with = "together_or_different_names",
            skip_serializing_if = "Vec::is_empty"
        )]
        together: Vec<crate::target::Together>,
        destination: CardDestination,
        /// "Then shuffle" (rule 701.24a), true for most searches. `false`
        /// when the card shuffles once for several searches ("repeat this
        /// process ... If you search your library this way, shuffle": an
        /// `Effect::Shuffle` after them, under
        /// `Condition::Happened { Searched, ThisResolution }`).
        #[serde(default = "yes", skip_serializing_if = "is_yes")]
        shuffle: bool,
    },
    /// "Exile cards from the top of [player's] library until you exile
    /// [a card matching the filter / cards with total mana value N or
    /// greater]" (rule 701.13a), one at a time, stopping when the condition
    /// is met or the library is empty. The exiled cards (the last one being
    /// the card that stopped it) are its result (`Objects::named`) for what follows
    /// ("cast that card", "put the exiled cards on the bottom").
    ExileFromTopUntil {
        player: PlayerRef,
        until: ExileUntil,
        /// The cards are exiled "with" the source, for its linked ability
        /// ("a card exiled with [this]", rules 607.1, 607.2a).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        with_source: bool,
    },
    /// "You may cast any number of spells from among [these cards]
    /// [without paying their mana costs]" (rule 608.2g: cast while this
    /// resolves): the controller casts them one at a time, in the order they
    /// choose, until they stop or none is left (lands can't be cast, 305.9).
    /// With `max`, "you may cast up to N spells from among them": they stop
    /// after N. With `play_lands`, "you may play lands and cast spells from
    /// among them": the land cards among them may be played too, in any
    /// order with the spells (rules 305.1, 305.2: only on the controller's
    /// turn and as one of their land plays).
    CastAnyNumber {
        what: Objects,
        free: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<u32>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        play_lands: bool,
        /// "Instant and/or sorcery spells" (rules 601.2b-c, 601.3): only
        /// spells matching this may be cast, judged on each spell as
        /// proposed (a split card's half, 709.3, a modal double-faced
        /// card's face, 712.9, an Adventure, 716.3), not on the card.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spells: Option<ObjectFilter>,
        /// "With total mana value N or less" (rules 601.2b-c, 202.3): the
        /// spells cast this way, as cast, have mana values adding up to at
        /// most N; N is fixed as this effect begins (608.2h), and each
        /// spell cast leaves its mana value less for the rest.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_total_mana_value: Option<Amount>,
        /// "If a spell cast this way would be put into your graveyard,
        /// exile it instead" (rules 614.1a, 400.7h).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        exiled_instead_of_graveyard: bool,
    },
    /// Reveal cards from the top of the library until one matches the
    /// filter (or `count` of them: "until you reveal X permanent cards",
    /// rule 701.20a, X computed as it begins, 608.2h); that card goes to
    /// `destination`, the rest to `rest`. The found cards, where they went,
    /// are its result (`Objects::named`) ("put that card onto the battlefield",
    /// rule 608.2c). With `choose`, the controller instead chooses which
    /// revealed cards go to `destination` (608.2d), the others to `rest`.
    /// With `rest: Stay`, every card revealed (the match included) is
    /// `Name::ALL_REVEALED` while it stays where it is ("put all revealed
    /// cards not cast this way on the bottom of your library").
    RevealUntil {
        player: PlayerRef,
        filter: ObjectFilter,
        destination: CardDestination,
        rest: RestDestination,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        count: Option<Amount>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        choose: Option<RevealedChoice>,
    },
    /// Look at cards and separate them into piles (two, or `piles`);
    /// `chooser` picks one pile, which goes to `chosen`, the others to
    /// `other` (Fact or Fiction style). The controller separates (or the
    /// player a surrounding `ChosenBy` names: "an opponent separates those
    /// cards into two piles"), the first player `chooser` refers to picks.
    /// Write it with `Effect::separate_piles`.
    SeparatePiles {
        from: CardSource,
        chooser: PlayerRef,
        chosen: CardDestination,
        other: CardDestination,
        /// "Looks at [the cards] and separates them into a face-down pile
        /// and a face-up pile" (rules 406.3, 700.3): only the player who
        /// separates sees the cards; the pile they name first is face down
        /// and the other is turned face up for everyone. Otherwise the
        /// cards are revealed (Fact or Fiction).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        face_down_pile: bool,
        /// "Looks at [the cards] and separates them into two face-down
        /// piles" (rules 406.3, 700.3): only the player who separates sees
        /// the cards; the one who chooses a pile sees how many are in each.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        all_face_down: bool,
        /// How many piles (rule 700.3: "separates ... into three piles");
        /// any may be empty (700.3d).
        #[serde(default = "two_piles", skip_serializing_if = "is_two_piles")]
        piles: u32,
        /// "Chooses one of their piles at random": no player picks; each
        /// pile is equally likely (`state.rng`).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        at_random: bool,
        /// The chosen pile joins the objects already chosen: those this effect
        /// chose for the players before ("each player separates ...
        /// Then each player ... sacrifices those permanents": rules 608.2e,
        /// 101.4).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        add_to_chosen: bool,
        /// Only the piles are made now, two of them, and a later
        /// `ChoosePile` has one chosen ("each player separates ... into two
        /// piles. For each player, one of their piles is chosen by ...":
        /// rules 101.4, 608.2c): the first pile's objects join
        /// its result (`Objects::named`); the other pile is what was separated and
        /// isn't there.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        choose_later: bool,
    },
    /// "[Chooser] chooses one of those piles. Put that pile [chosen] and
    /// the other [other]" (rules 700.3, 608.2d) for two piles the
    /// instructions already made ("exile the top three cards ... in a
    /// face-down pile, then ... in another face-down pile"), not separated
    /// by a player (`SeparatePiles` for that): the first player `chooser`
    /// denotes picks between `piles[0]` and `piles[1]`, either of which may
    /// be empty (700.3d).
    ChoosePile {
        piles: [Objects; 2],
        chooser: PlayerRef,
        chosen: CardDestination,
        other: CardDestination,
        /// The chosen pile joins the objects already chosen: those this effect
        /// chose before, as for `SeparatePiles`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        add_to_chosen: bool,
    },
    /// The chooser chooses `count` objects matching the filter (or `count`
    /// of each permanent type, `per_type`); they are
    /// its result (`Objects::named`).
    ChooseObjects {
        chooser: PlayerRef,
        filter: ObjectFilter,
        /// How many (rule 608.2d: a number the text defines is computed as
        /// the choice is made: "a number of cards equal to one plus ...").
        /// (A plain number, as states saved before it was an `Amount` have
        /// it, still reads as `Fixed`.)
        #[serde(deserialize_with = "amount_or_number")]
        count: Amount,
        /// The chosen objects join those chosen before rather than
        /// replacing them: "each player chooses ..., then
        /// [one action on] those" (rules 608.2e, 101.4: the choices are
        /// made in turn, then the action happens once, to all of them).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        add_to_chosen: bool,
        per_type: bool,
        /// "Choose up to `count`" / "any number of" (with `u32::MAX`): fewer
        /// may be chosen, none included (rule 107.1c).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        up_to: bool,
        /// Requirements on the chosen objects as a whole (rule 608.2d: "any
        /// number of creatures with total power 4 or less").
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        together: Vec<crate::target::Together>,
    },
    /// "[Damage dealt by] one of those [spells]" (rule 608.2d): the
    /// controller chooses one of the objects `Objects` denotes, which needn't
    /// exist any more; it is its result (`Objects::named`). One that went to
    /// a hidden zone where they can't tell which it is (shuffled into a
    /// library) is offered as the object it was before (608.2h).
    ChooseOneOf(Objects),
    /// "Attach [these Auras] to [that player]" (rules 701.3a, 702.5d,
    /// 702.16c): each that can enchant the first player `player` denotes
    /// becomes attached to them; any other (an Equipment, an Aura that
    /// enchants permanents) stays where it is (303.4j).
    AttachToThatPlayer {
        what: Objects,
        player: PlayerRef,
    },
    /// Attach each Aura or Equipment `what` denotes to the first object
    /// `to` denotes (rule 701.3a); its number (`Amount::named`) is how many became
    /// attached (701.3b: not one already attached to it, nor one that
    /// can't be).
    Attach {
        what: Objects,
        to: Objects,
    },
    /// Unattach each Aura, Equipment or Fortification this denotes (rule
    /// 701.3d): it stays on the battlefield attached to nothing, and
    /// becomes unattached from what it was attached to (603.10c).
    Unattach(Objects),
    /// Rule 702.95a: "pair [the first object `first` denotes] with [the
    /// first object `second` denotes]", a soulbond ability's instruction
    /// (`mechanics::soulbond`). 702.95c: neither becomes paired unless both
    /// are still creatures on the battlefield under the ability's
    /// controller's control (and, 702.95d, both still unpaired). With
    /// `optional` ("you may pair"), the controller is asked only when they
    /// can be paired (603.4: the intervening "if" of soulbond's second
    /// ability, judged as the game is now).
    Pair {
        first: Objects,
        second: Objects,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
    },
    /// "[Player] blights N" (rule 701.68a: puts N -1/-1 counters on a
    /// creature they control, chosen as this resolves; `mechanics::blight`).
    /// The creature is "the blighted creature" (`Name::BLIGHTED`,
    /// 701.68c). With `optional` ("you may blight N"), the player may
    /// decline; one with no creature can't blight (701.68b). `then` runs if
    /// they blighted ("if you do"), `otherwise` if they didn't.
    Blight {
        player: PlayerRef,
        count: Amount,
        optional: bool,
        then: Option<Box<Effect>>,
        otherwise: Option<Box<Effect>>,
    },
    /// "[Payer] may pay [cost]. If they do, [then]" / "[otherwise] unless
    /// [payer] pays [cost]" (rules 118.12, 118.12a).
    PayOrElse {
        payer: PlayerRef,
        cost: ResolutionCost,
        then: Option<Box<Effect>>,
        otherwise: Option<Box<Effect>>,
    },
    /// "Any player may pay [cost]. If a player does, [then]" / "[otherwise]
    /// unless any player pays [cost]" (rules 118.12, 118.12a): offered to
    /// each player in APNAP order (101.4), also once another has paid; then
    /// `then` once, or `otherwise` if they've all declined.
    AnyPlayerMayPay {
        cost: ResolutionCost,
        then: Option<Box<Effect>>,
        otherwise: Option<Box<Effect>>,
    },
    /// "You may play/cast [these cards] [this turn / until the end of your
    /// next turn]" (rule 601.3; 601.1a: "play" means play as a land or
    /// cast, whichever applies, unless `cast_only`), optionally choosing only `choose` of them;
    /// `free`: without paying their mana costs (118.9).
    MayPlay {
        what: Objects,
        choose: Option<u32>,
        until: PlayUntil,
        free: bool,
        cast_only: bool,
        /// Who may play it (the controller unless stated) and the terms
        /// that come with it.
        #[serde(default)]
        terms: PlayTerms,
    },
    /// "[Player] gets an emblem with [abilities]" (rule 114).
    CreateEmblem {
        abilities: Vec<crate::ability::Ability>,
        /// Rule 114.2: "[player] gets an emblem": each player this denotes
        /// gets one, owned and controlled by them ("target opponent gets
        /// an emblem", "each opponent gets an emblem").
        #[serde(default = "PlayerRef::controller")]
        player: PlayerRef,
    },
    /// Copy the activated or triggered ability on the stack that the target
    /// at this index is (rules 707.10, 707.10b-c): the copy has the same
    /// source, isn't activated or triggered, and its controller may choose
    /// new targets.
    CopyAbility {
        #[serde(deserialize_with = "object_or_saved_target")]
        target: Objects,
    },
    /// "Copy that spell for each other permanent or player it could target;
    /// each copy targets a different one of them" (rule 707.10d), for a
    /// spell or ability; with several targets, each of a copy's is that one,
    /// if it's legal for all of them. `among`: only the others matching this
    /// filter ("for each other creature they control that the spell could
    /// target"); `copier`: who copies it and controls the copies (707.10c:
    /// "that player copies that spell"), the controller of the spell or
    /// ability by default. Build it with
    /// `Effect::copy_spell_for_each_other_target` or
    /// `copy_ability_for_each_other_target`.
    CopySpellForEachOtherTarget {
        #[serde(deserialize_with = "object_or_saved_target")]
        target: Objects,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        among: Option<ObjectFilter>,
        #[serde(
            default = "PlayerRef::controller",
            skip_serializing_if = "PlayerRef::is_controller"
        )]
        copier: PlayerRef,
        #[serde(default, skip_serializing_if = "CopyStage::is_begins")]
        stage: CopyStage,
    },
    /// Copy each of `spells` `count` times (rule 707.10): "copy target
    /// spell" (`Objects::Target`), "copy each of those spells twice"
    /// (`Objects::CastThisWay`); what each copy targets is `copy_targets`
    /// (707.10, 707.10c, 707.10e). Build it with `Effect::copy_spell(..)`,
    /// `Effect::copy_spells(..)` and their siblings. (States saved when
    /// only a target could be copied have the target's index, `target`.)
    CopySpell {
        #[serde(alias = "target", deserialize_with = "objects_or_target_index")]
        spells: Objects,
        count: Amount,
        /// Rules 707.10 / 707.9b: exceptions to the copy's copiable values
        /// ("except the copy isn't legendary"); the permanent the copy
        /// becomes has them too.
        #[serde(default)]
        except: crate::ability::CopyExceptions,
        /// What the copy targets: the original's targets, which its
        /// controller may change only when the text says so (707.10,
        /// 707.10c), or the object the text names (707.10e).
        #[serde(
            default,
            deserialize_with = "CopyTargets::deserialize_saved",
            skip_serializing_if = "CopyTargets::is_default"
        )]
        copy_targets: CopyTargets,
        /// Who copies it and controls the copies (707.10c), the controller
        /// of the spell or ability by default.
        #[serde(
            default = "PlayerRef::controller",
            skip_serializing_if = "PlayerRef::is_controller"
        )]
        copier: PlayerRef,
        #[serde(default, skip_serializing_if = "CopyStage::is_begins")]
        stage: CopyStage,
    },
    /// "[Each of these players] copies [target spell]. Each of those
    /// players may choose new targets for their copy" (rules 707.10,
    /// 707.10c): like `CopySpell` once, but the copy is created and
    /// controlled by each player `copier` denotes, who chooses its new
    /// targets. A spell countered earlier by this spell or ability ("copy
    /// the spell countered this way") is copied as it last existed on the
    /// stack (608.2h).
    CopySpellBy {
        /// The spell ("copy this spell": `Objects::This`, as it resolves).
        /// (States saved when only a target could be copied have the
        /// target's index, `target`.)
        #[serde(alias = "target", deserialize_with = "objects_or_target_index")]
        spell: Objects,
        copier: PlayerRef,
    },
    /// "Double the value of X" (rules 107.3, 107.3i), for these spells on
    /// the stack: every X of each is twice what was chosen, in its mana
    /// value (202.3e) and in what it becomes too. Nothing more is paid.
    DoubleX(Objects),
    /// "Change a target of target spell or ability to [object]" (rule
    /// 115.7b: one of its targets becomes `to`, which must be a legal
    /// target for it, 115.7a; with several targets it could replace, the
    /// controller chooses which; with none, nothing changes).
    ChangeATargetTo {
        #[serde(deserialize_with = "object_or_saved_target")]
        target: Objects,
        to: Objects,
    },
    /// "Reselect its target at random" (rule 115.7): the one target of a
    /// spell or ability becomes one picked at random among all its legal
    /// targets, the one it has included. Nothing for one with no target or
    /// several. Written with `Effect::reselect_target_at_random`.
    ReselectTargetAtRandom {
        target: Objects,
        /// "Reselect the targets at random": one with several, too, each
        /// on its own, in turn.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        every: bool,
        /// "The new targets can't be [permanents you control]": none of
        /// these, "you" being this effect's controller. A target nothing
        /// else could be stays as it is.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        not_objects: Option<ObjectFilter>,
        /// "The new targets can't be [you]".
        #[serde(default, skip_serializing_if = "Option::is_none")]
        not_players: Option<crate::target::ControllerFilter>,
    },
    /// Engine-internal: the target at `index` of the spell or ability
    /// `entry` (its object id, or `ability_id`) becomes `to` (rule 115.7b).
    SetTargetOf {
        entry: ObjectId,
        index: usize,
        to: ObjectId,
    },
    /// Create a delayed triggered ability (603.7; rule 610.2: a one-shot
    /// effect that does something later) that runs `effect` when `at`
    /// happens. It remembers what its creator was about (603.7c): the
    /// targets, by the same numbers after its own; what each name its effect
    /// reads holds then (`Effect::named`); and, for each
    /// name its own event has nothing for, what the creator's event was
    /// about (`Objects::Triggering`). "That player" of a
    /// `ForEachPlayer` it was created inside is still `PlayerRef::ThatPlayer`.
    Delayed {
        at: crate::state::DelayedAt,
        effect: Box<Effect>,
        /// Its own targets (rule 603.3d: chosen as it's put on the stack),
        /// which come first, before the current targets.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        targets: Vec<crate::target::TargetSpec>,
        /// "[When ...] this turn" (rule 603.7b: a stated duration): if it
        /// hasn't triggered by the cleanup step, it ends.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        this_turn: bool,
    },
    /// "When you do, [effect]" (rule 603.12): a reflexive triggered ability.
    /// Reached only if the action it refers to happened (it follows that
    /// action, e.g. in a `PayOrElse`'s `then`), and each time it's reached
    /// (603.12a: once for each time the event happens), so it triggers as it is
    /// created and goes on the stack the next time a player would receive
    /// priority, choosing `targets` then (603.3d).
    ReflexiveTrigger {
        targets: Vec<crate::target::TargetSpec>,
        effect: Box<Effect>,
    },
    /// "When you do, choose [up to] N —" (rules 603.12, 700.2d): a modal
    /// reflexive triggered ability, reached like `ReflexiveTrigger`. How
    /// many modes (`choose`, "up to that many") is computed as it
    /// triggers; its controller chooses them, each with its own targets,
    /// as it's put on the stack (603.3c); with `up_to`, fewer (none
    /// included, 700.2b: then it's removed).
    ReflexiveModalTrigger {
        modes: Vec<crate::ability::SpellMode>,
        choose: Amount,
        up_to: bool,
    },
    /// "Change the target of target spell or ability with a single target"
    /// / "that targets only [this creature]" (rules 115.7a, 115.9c): with
    /// one object or player chosen for each of several targets, each
    /// changes to another legal one, or none does. With `new_target`, "the
    /// new target must be [a player]" / "change that spell's target to
    /// another [creature]": the new target must be that too.
    ChangeTargetOfTarget {
        target: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        new_target: Option<Box<crate::target::TargetFilter>>,
    },
    /// "Change the text of [these objects] by replacing all instances of
    /// one [color word / basic land type] with another" (rules 612.1,
    /// 612.2), one kind of word (`words`; `None`: either): the controller
    /// chooses the words as it resolves, and the effect lasts indefinitely
    /// (611.2a) or, with `until_end_of_turn`, for the turn (514.2). Built
    /// with `Effect::change_text_words(..)` /
    /// `change_text_until_end_of_turn(..)`.
    ChangeTextWords {
        what: Objects,
        #[serde(default)]
        words: Option<TextWordKind>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        until_end_of_turn: bool,
    },
    /// "Change the text of [these objects] by replacing all instances of
    /// one creature type with another" (rules 612.1, 612.2a): the
    /// controller names the two types as it resolves; the new one can't be
    /// any of `not_to` ("the new creature type can't be Wall"). With `to`,
    /// "... with [that type]": only the one replaced is chosen. Built with
    /// `Effect::change_creature_type_text_to(..)`.
    ChangeCreatureTypeText {
        what: Objects,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        not_to: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<String>,
    },
    /// "You may change any targets of target spell or ability" (rule
    /// 115.7c): any number of its targets may be changed, each to a legal
    /// one.
    ChangeAnyTargetsOfTarget {
        #[serde(deserialize_with = "object_or_saved_target")]
        target: Objects,
    },
    /// "Change the target(s) of target spell or ability" (rule 115.7a):
    /// every target it has is changed, each to another legal target, or
    /// none is: when one of them can't be changed to another legal target,
    /// nothing changes. "You may change the targets" is this under
    /// `Effect::Optional`. It does nothing to one with no targets.
    ChangeTheTargetsOfTarget {
        target: usize,
    },
    /// "End the turn" (rule 725.1).
    EndTheTurn,
    /// "End the combat phase" (rule 725.2): outside a combat phase nothing
    /// happens (725.2g).
    EndTheCombatPhase,
    /// A prevention or redirection shield until end of turn (rules 615.7-
    /// 615.9, 614.9): see `DamageShield`.
    DamageShield(DamageShield),
    /// "Until end of turn, you may pay [cost] any time you could cast an
    /// instant. If you do, [effect]" (rule 116.2c: taking that action later
    /// is a special action, `GameAction::TakeSpecialAction`); `effect`
    /// refers to this spell's or ability's targets.
    GrantSpecialAction {
        cost: crate::mana::ManaCost,
        effect: Box<Effect>,
    },
    /// "[Effect]. You may pay [cost] to end this effect" (rule 116.2c: a
    /// special action, any time they have priority for as long as it
    /// lasts): the continuous effects `effect` creates end together.
    MayPayToEnd {
        effect: Box<Effect>,
        cost: crate::mana::ManaCost,
    },
    /// "[Delayed triggered ability] unless [payer] pays [cost] before
    /// that [step]" (rules 116.2c, 603.7): until the delayed triggered
    /// ability the previous instruction created triggers, `payer` may pay
    /// `cost` any time they have priority (a special action,
    /// `GameAction::TakeSpecialAction`) to stop it from triggering. Written
    /// with `Effect::delayed(..).unless_paid_before(payer, cost)`.
    MayPayToStopDelayedTrigger {
        payer: PlayerRef,
        cost: crate::mana::ManaCost,
    },
    /// "[These permanents] become a copy of [the object `of` denotes],
    /// except ..." (rules 707.2, 707.4, 707.9): each permanent `what`
    /// denotes (this one by default) gets the copied values as its copiable
    /// values, modified by `except`; with `keep_this_ability`, "and it has
    /// this ability" (the resolving ability, 707.9a). A duration other than
    /// "until end of turn" wraps this in `ForAsLongAs` / `UntilYourNextTurn`
    /// with `until_end_of_turn` set (rule 611.2a-b: the copy then ends
    /// with that duration). Of a permanent that's still entering ("as this
    /// enters, you may exile a card. If you do, it enters as a copy of that
    /// card", in `StaticAbility::AsEntersChooseObject`), it enters as the
    /// copy, with that card's own "as this enters" choices (707.5).
    BecomeCopy {
        /// The permanents that become the copy ("enchanted creature",
        /// "target artifact", "each nonland permanent you control").
        #[serde(default = "Objects::this", skip_serializing_if = "Objects::is_this")]
        what: Objects,
        of: Objects,
        except: crate::ability::CopyExceptions,
        keep_this_ability: bool,
        /// "... until end of turn" (rule 611.2a: the stated duration);
        /// otherwise it lasts indefinitely.
        #[serde(default)]
        until_end_of_turn: bool,
    },
    /// Engine-internal (rule 702.122): the source Vehicle's crew ability
    /// resolved, so it "becomes crewed".
    BecomesCrewed,
    /// Rule 702.24a: this permanent's cumulative upkeep was paid
    /// (`GameEvent::CumulativeUpkeepPaid`, with the mana the payment spent):
    /// follows the payment in `Ability::cumulative_upkeep`.
    CumulativeUpkeepPaid,
    /// Rule 702.24a: this permanent's cumulative upkeep wasn't paid
    /// (`GameEvent::CumulativeUpkeepUnpaid`): the controller of the ability
    /// chose not to pay it, or couldn't. Comes before the sacrifice in
    /// `Ability::cumulative_upkeep`.
    CumulativeUpkeepUnpaid,
    /// Rule 702.30a: this permanent's echo cost was paid
    /// (`GameEvent::EchoPaid`): follows the payment in `Ability::echo`.
    EchoPaid,
    /// Rule 702.65a: "exchange this permanent with [an Aura card in your
    /// hand]": the first card `with` denotes, if it's still in its owner's
    /// hand, enters attached to what this Aura is attached to and this
    /// Aura returns to its owner's hand. Rule 702.65b: if either half can't
    /// be completed (this Aura isn't on the battlefield attached to an
    /// object, the card isn't an Aura in hand, or it can't legally enchant
    /// that object) nothing happens. Built by `Ability::aura_swap`.
    AuraSwap {
        with: Objects,
    },
    /// "Shuffle your library" (rule 701.24a).
    Shuffle {
        player: PlayerRef,
    },
    /// "Double the amount of each type of unspent mana you have" (rule
    /// 701.10f).
    DoubleMana,
    /// "[Player] loses all unspent mana" (rule 106.4): their mana pool
    /// empties, whatever keeps mana as steps and phases end.
    /// The mana lost this way is counted by its number (`Amount::named`) and added by
    /// `AddManaLostThisWay`; mana that "becomes [type] instead" isn't lost
    /// (614.1a).
    LoseUnspentMana(PlayerRef),
    /// "You add the mana lost this way" (rule 106.13), after
    /// `LoseUnspentMana`: the same mana, from the same sources and with the
    /// same restrictions and additional effects.
    AddManaLostThisWay,
    /// "[Player] activates a mana ability of each [permanent] they control"
    /// (rules 605.3, 608.2d): the first player `player` denotes, for each
    /// permanent matching the filter they control as it begins, in the
    /// order they choose, activates one of its mana abilities as they would
    /// any time (`EffectChoice::ActivateManaAbilities`), so what triggers
    /// on that triggers. A permanent with no mana ability they can activate
    /// is skipped (609.3).
    ActivateManaAbilityOfEach {
        player: PlayerRef,
        what: ObjectFilter,
    },
    /// "The damage can't be prevented" (rule 615.12): damage this spell or
    /// ability's source deals for the rest of this resolution can't be
    /// prevented (`Duration::UntilResolved`), whatever it deals afterwards.
    DamageCantBePrevented,
    /// "Exchange life totals with [player]" (rules 701.12a, 701.12c).
    ExchangeLifeTotals {
        a: PlayerRef,
        b: PlayerRef,
    },
    /// "Exchange [player]'s life total with [object]'s power / toughness"
    /// (rule 701.12g: exchanging two numerical values): the player gains or
    /// loses life to equal the old value, and an effect sets the value to
    /// the old life total (613.4b). Rule 701.12a: if the player's life total
    /// can't change that way (119.7-8), or the object has no such value,
    /// nothing is exchanged.
    ExchangeLifeWithPowerToughness {
        player: PlayerRef,
        what: Objects,
        toughness: bool,
    },
    /// "Exchange your [zone A] and [zone B]" (rules 701.12d, 701.12f):
    /// the cards in the player's two zones trade places at once, even if
    /// one of them is empty. `a` and `b` are among `Hand`, `Library` and
    /// `Graveyard`; written with `Effect::exchange_zones`. Saved as
    /// `ExchangeGraveyardAndLibrary` before it named its zones, it loads as
    /// graveyard and library.
    #[serde(alias = "ExchangeGraveyardAndLibrary")]
    ExchangeZones {
        player: PlayerRef,
        #[serde(default = "FilterZone::graveyard")]
        a: FilterZone,
        #[serde(default = "FilterZone::library")]
        b: FilterZone,
    },
    /// The controller chooses any number of the objects matching `filter` to
    /// put a counter of this kind on, or (`remove`) to remove one from, which
    /// the question says (rules 608.2d, 122.1): time travel's choice
    /// (701.56a, `Effect::time_travel`). They are its result
    /// (`Objects::named`); the counters are the next instruction's.
    ChooseForCounter {
        filter: ObjectFilter,
        counter: crate::object::CounterKind,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        remove: bool,
    },
    /// "[Players] face a villainous choice — [A], or [B]" (rule 701.55):
    /// each of them, in APNAP order, chooses one of the options and it
    /// happens before the next chooses (701.55d). "That player" is the one
    /// facing it; every other choice an option makes is its controller's
    /// unless it says whose it is. Written with
    /// `Effect::faces_villainous_choice`.
    VillainousChoice {
        players: PlayerRef,
        options: Vec<Effect>,
    },
    /// Engine-internal: one player facing a villainous choice, after the
    /// effects that have them face it additional times (rule 701.55c).
    VillainousChoiceOnce {
        player: PlayerId,
        options: Vec<Effect>,
    },
    /// An instruction with the card's own words for it, shown when it's one
    /// of the options of a choice.
    Worded {
        text: String,
        effect: Box<Effect>,
    },
    /// Proliferate (rule 701.34a): the controller chooses any number of
    /// permanents and/or players that have a counter, and each gets one
    /// more counter of each kind it already has. Replacement effects on
    /// proliferating (`ProposedEvent::Proliferate`, 614.1a) apply first.
    Proliferate,
    /// Engine-internal: one proliferate (rule 701.34a), after replacement
    /// effects on proliferating; ends with `GameEvent::Proliferated`.
    ProliferateOnce,
    /// "For each kind of counter on [target permanent or player], give that
    /// permanent or player another counter of that kind" (rule 122.6, as
    /// proliferate does to each chosen one, 701.34a): the target at this
    /// index; a player's counters are poison counters (122.1f).
    /// `or_remove`: "for each kind of counter on target permanent, put
    /// another counter of that kind on it or remove one from it": for each
    /// kind, in turn, the controller chooses which (rules 122.6, 608.2d).
    AnotherCounterOfEachKind {
        target: usize,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        or_remove: bool,
    },
    /// "Choose a counter on [each of these]. Put an additional counter of
    /// that kind on that permanent" (rules 122.6, 608.2d): for each one, the
    /// controller chooses one kind among those on it
    /// (`EffectChoice::CounterKind`; nothing to choose with one kind, and
    /// nothing happens with none). It may be a card in another zone ("target
    /// permanent or suspended card"). `or_remove`: "remove that counter from
    /// it or put another of those counters on it": the controller then
    /// chooses which (608.2d). `optional`: "you may put an additional
    /// counter": none is one of the choices. Written with
    /// `Effect::another_counter_of_chosen_kind` / `.or_remove_it()` /
    /// `Effect::may_put_another_counter_of_chosen_kind`.
    AnotherCounterOfChosenKind {
        /// (Saved as a target's index before it could be any object.)
        #[serde(alias = "target", deserialize_with = "object_or_saved_target")]
        on: Objects,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        or_remove: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
    },
    /// "Choose a counter on [an object]. Put a counter of that kind on
    /// [objects]" (rules 122.1, 122.6, 608.2d): the controller chooses one
    /// kind among those on the first of `on` (`EffectChoice::CounterKind`;
    /// nothing happens with none), and each object `onto` denotes gets one of
    /// it at the same time, `only_if_lacking` only if it has none of that kind.
    CounterOfChosenKind {
        on: Objects,
        onto: Objects,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        only_if_lacking: bool,
    },
    /// Engine-internal (`CounterOfChosenKind`): one counter of the kind
    /// chosen on each of these that has none of it.
    CounterWhereLacking {
        on: Vec<crate::ids::ObjectId>,
        counter: CounterKind,
    },
    /// "For each kind of counter among [objects matching `among`], you may put
    /// your choice of [an `or` counter] or a counter of that kind on
    /// [`onto`]" (rules 122.1, 122.6, 608.2d): the kinds are found as it
    /// begins, and the controller decides for each in turn.
    MayCounterForEachKindAmong {
        among: ObjectFilter,
        onto: Objects,
        or: CounterKind,
    },
    /// "For each kind of counter among [objects matching `among`], put a
    /// counter of that kind on [one of the objects `onto` denotes]" (rules
    /// 122.1, 122.6, 608.2d): the kinds are found as it begins; for each
    /// one, the controller chooses one of those objects still on the
    /// battlefield (`EffectChoice::ChooseObjects` with `counter`) and puts
    /// one counter of that kind on it.
    CounterOfEachKindAmong {
        among: ObjectFilter,
        onto: Objects,
    },
    /// Engine-internal (`CounterOfEachKindAmong`): one counter of this kind
    /// on one of these objects, chosen by the controller if more than one
    /// is still on the battlefield.
    CounterOnOneOf {
        counter: CounterKind,
        candidates: Vec<crate::ids::ObjectId>,
    },
    /// "Reselect which player or permanent [attacking creatures are]
    /// attacking" (rule 508.7): the controller picks among what the
    /// creature's controller could attack (508.7c: an opponent or a
    /// planeswalker an opponent controls, the current choice included). The
    /// creature stays in combat and hasn't attacked again (508.7a), and
    /// attack requirements and restrictions don't apply (508.7b).
    ReselectAttacked(Objects),
    /// "Reselect which player [attacking creatures are] attacking" (rule
    /// 508.7): as `ReselectAttacked`, but only among players, and only for a
    /// creature attacking a player.
    ReselectAttackedPlayer(Objects),
    /// "Exchange control of [a] and [b]" (rules 701.12a-b): if both are
    /// still there and controlled by different players, each player gains
    /// control of the other's; otherwise nothing happens. Either may be a
    /// spell on the stack ("exchange control of this creature and that
    /// spell"): the spell is then its new controller's, who resolves it
    /// (and a permanent spell enters under their control, rule 110.2b).
    /// Its number (`Amount::named`) is 1 if they were exchanged ("if those
    /// permanents are exchanged this way", 701.12b), else 0. Either may be
    /// several objects ("those players exchange control of those
    /// creatures"): all of `a` controlled by one player and all of `b` by
    /// another change hands at once, or none do.
    ExchangeControl {
        a: Objects,
        b: Objects,
    },
    /// "Exchange the text boxes of [a] and [b]" (rules 612.5, 701.12h): each
    /// one's rules text becomes what the other's was, indefinitely (611.2a).
    /// If either isn't there (701.12a), or they're the same permanent,
    /// nothing happens.
    ExchangeTextBoxes {
        a: Objects,
        b: Objects,
    },
    /// "X is [amount]" where the text defines X (rule 107.3c): from here on
    /// in this resolution `Amount::X` is this number, determined now
    /// (608.2h); a delayed triggered ability created afterwards uses it
    /// (107.3n).
    SetX(Amount),
    /// "The value of X becomes [value]" (rule 107.3): of each spell and
    /// ability among `of` that is on the stack ("whenever you cast a spell
    /// with {X} in its mana cost, you may have the value of X become 5");
    /// 107.3i: every X of it has that value from then on. An ability is the
    /// one an `EventKind::AbilityActivated` trigger is about
    /// (`Objects::TriggeringOther`).
    SetXOf {
        of: Objects,
        value: Amount,
    },
    /// "Venture into the dungeon" (rule 701.49; `mechanics::dungeon`), for
    /// the controller.
    Venture,
    /// "Venture into Undercity" (rule 701.49d; `mechanics::dungeon`), for
    /// the controller (or the player bound by an enclosing `ForEachPlayer`):
    /// with no dungeon in the command zone, Undercity is brought in;
    /// otherwise as `Venture`.
    VentureIntoUndercity,
    /// "[Player] becomes the monarch" (rules 726.1, 726.3;
    /// `mechanics::monarch`).
    BecomeMonarch(PlayerRef),
    /// "[Player] takes the initiative" (rules 727.1-727.5;
    /// `mechanics::initiative`).
    TakeInitiative(PlayerRef),
    /// "Roll a d[N]" with its modifiers and results table, or several dice
    /// at once (rule 706; `mechanics::dice`, built with `Effect::roll_die`
    /// or `Effect::roll_dice`).
    RollDie(Box<crate::mechanics::dice::DieRoll>),
    /// "You may reroll any number of this creature's stored results" (rule
    /// 706.8b): of the source's.
    RerollStoredResults,
    /// "Roll again" (rule 706.3c): the die roll this is part of, again,
    /// with the same die, modifiers and table.
    RollAgain,
    /// Of the results of the dice just rolled, the one chosen and the
    /// other(s), for what follows (`mechanics::dice::ChosenResult`). Only
    /// the engine makes it.
    KeepResult {
        that: i32,
        other: i32,
        names: crate::mechanics::dice::ChosenResult,
    },
    /// "Flip [N] coins", all at once (rule 705.2): its number
    /// (`Amount::named`) is the number of heads, with the game's random
    /// number generator. Written with `Effect::flip_coins(..)`, or
    /// `Effect::flip_and_call_coins(..)` when each flip is won or lost.
    FlipCoins {
        #[serde(deserialize_with = "amount_or_number")]
        count: Amount,
        /// "For each flip you win" (rule 705.2): the player calls each coin,
        /// and wins or loses each flip; its number is the flips won.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        called: bool,
    },
    /// "[Player] flips a coin until they lose a flip" (rule 705.2: the
    /// flipper calls, as for `FlipCoin`): its number (`Amount::named`) is the number
    /// of flips won ("for each flip you won"). Rule 104.4b: if every flip
    /// would be won (705.3, an effect that doesn't stop applying), the
    /// flipping never ends and the game is a draw. Written with
    /// `Effect::flip_coins_until_lost(..)`.
    FlipCoinsUntilLost {
        player: PlayerRef,
        /// "Flip a coin that many times or until you lose a flip, whichever
        /// comes first": no more flips than this.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at_most: Option<Amount>,
    },
    /// "Flip a coin for each [object]" (rule 705.2: only heads or tails
    /// matters), its controller flipping one coin per object `what` denotes
    /// (determined as it begins): those whose coin came up tails become
    /// its result (`Objects::named`) ("each creature whose coin comes up tails", rule
    /// 608.2c) and its number (`Amount::named`) is how many. Written with
    /// `Effect::flip_coin_for_each(..)`.
    FlipCoinForEach(Objects),
    /// "Each [player] flips a coin" (rule 705.2: only heads or tails
    /// matters, nobody calls it): each player `players` denotes flips one,
    /// once each, all together. Those whose coin came up tails are
    /// `PlayerRef::CoinCameUpTails` ("each player whose coin comes up
    /// tails", 608.2c) until the next such flip of this resolution, and
    /// its number (`Amount::named`) is how many.
    EachFlipsCoin {
        players: Vec<PlayerRef>,
    },
    /// "[Player] flips a coin. If [they] win the flip, [won]. If [they]
    /// lose the flip, [lost]" (rule 705.2: the flipper calls heads or
    /// tails and wins if the call matches). The engine calls heads for
    /// them: the coin is random (705.1) and the call is made before it's
    /// flipped, so which side is called doesn't change whether the flip is
    /// won. Its number (`Amount::named`) is 1 if it was won, else 0.
    FlipCoin {
        player: PlayerRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        won: Option<Box<Effect>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lost: Option<Box<Effect>>,
    },
    /// Of a coin flipped twice (`StaticAbility::CoinsFlippedTwice`), the one
    /// that counts: the flip its player won (with `called`, 705.2) or the
    /// one that came up heads, or the other one. Only the engine makes it.
    KeepCoin {
        up: bool,
        called: bool,
    },
    /// "[Player] skips their next N turns" (rules 614.10 / 614.10a: each
    /// skips one occurrence; a skipped turn isn't taken at all).
    SkipTurns {
        player: PlayerRef,
        count: Amount,
    },
    /// "[Player] skips their next [step]" (rules 500.11, 614.10, 614.10a).
    SkipNextStep {
        player: PlayerRef,
        step: crate::turn::Step,
    },
    /// Continuous effects `effect` creates "until end of turn" last "until
    /// end of combat" instead (rule 511.2). The inner effect must not ask
    /// for choices.
    UntilEndOfCombat(Box<Effect>),
    /// Continuous effects `effect` creates "until end of turn" last "until
    /// your next turn" instead (rule 611.2a: as long as the effect says):
    /// they end as the controller's next turn begins (500.4); so do
    /// abilities `GrantPlayerAbilities` gives them there ("until your next
    /// turn, each creature attacks each combat if able"). The inner effect
    /// must not ask for choices.
    UntilYourNextTurn(Box<Effect>),
    /// `UntilYourNextTurn` for another player's: "until that player's next
    /// turn" (rule 611.2a).
    UntilNextTurnOf {
        player: PlayerRef,
        effect: Box<Effect>,
    },
    /// Continuous effects `effect` creates "until end of turn" last "until
    /// the end of your next turn" instead (rule 611.2a: as long as the
    /// effect says): they end in the cleanup step of the controller's next
    /// turn (514.2), control changes reverting then. The inner effect must
    /// not ask for choices.
    UntilEndOfYourNextTurn(Box<Effect>),
    /// Continuous effects `effect` creates "until end of turn" last "for as
    /// long as [the condition]" instead (rule 611.2b): they end as soon as
    /// it stops holding (control changes reverting, 613.1b). If it doesn't
    /// hold as this resolves, the duration never starts and `effect` does
    /// nothing. The other durations `ForAsLongAs` names (611.2a: "until
    /// your next upkeep", "during its controller's next untap step") last
    /// as they say. The inner effect must create only continuous effects
    /// and not ask for choices.
    ForAsLongAs {
        condition: ForAsLongAs,
        effect: Box<Effect>,
    },
    /// "[You / that player] get(s) an additional [step] after this step"
    /// (rule 500.9); rule 500.10a: only on that player's own turn. Built
    /// with `Effect::additional_step` / `additional_step_for`. (Saved
    /// before it named a player, it was the step alone: "you".)
    AdditionalStep(#[serde(deserialize_with = "additional_step_or_step")] AdditionalStep),
    /// "You get [count] additional [step] steps after this phase" (rule
    /// 500.10: each is the phase that normally contains that step, created
    /// directly after the current phase, whose other steps are skipped,
    /// 500.11). Rule 500.10a: not on another player's turn. Nothing during
    /// the ending phase (no phase follows it in the turn).
    AdditionalStepsAfterPhase {
        step: crate::turn::Step,
        count: Amount,
    },
    /// "[These attacking creatures] become blocked" (rule 509.1h: an effect
    /// says so; 509.3c: "becomes blocked" abilities trigger).
    BecomeBlocked(Objects),
    /// "Remove [these creatures] from combat" (rule 506.4): each stops being
    /// an attacking, blocking, blocked or unblocked creature; an attacker it
    /// was blocking stays blocked (509.1h).
    RemoveFromCombat(Objects),
    /// "Remove [these blocking creatures] from combat. Creatures [each] was
    /// blocking that hadn't become blocked by another creature this combat
    /// become unblocked" (rules 506.4, 509.1h: an effect says the attacker
    /// becomes unblocked): an attacker another creature blocked this combat
    /// stays blocked, even if that creature has left combat since. One that
    /// becomes unblocked deals its combat damage to what it's attacking
    /// (510.1b); "attacks and isn't blocked" doesn't trigger.
    RemoveFromCombatAndUnblock(Objects),
    /// "[Blocker] blocks [attacker]": an effect makes a creature a blocking
    /// creature blocking that attacking creature (rule 509.1h: the attacker
    /// becomes blocked, if it wasn't), outside the declaration of blockers
    /// (so no blocking restriction or cost applies). Its "whenever [this]
    /// blocks" and the attacker's "becomes blocked by a creature" abilities
    /// trigger, the attacker's "becomes blocked" only if it was unblocked
    /// (509.3a-d; Balduvian Warlord's rulings). Nothing happens unless the
    /// blocker is a creature on the battlefield and the attacker is still
    /// attacking.
    BlockCreature {
        blocker: Objects,
        attacker: Objects,
    },
    /// "If each of [two blocking creatures] could block all creatures the
    /// other is blocking, remove both from combat. Each one then blocks all
    /// creatures the other was blocking" / "if each of [two blocked
    /// attacking creatures] could be blocked by all creatures the other is
    /// blocked by, each creature that's blocking exactly one of them stops
    /// blocking it and is blocking the other" (rules 509.1b, 509.1h,
    /// 506.4): the two objects are both blocking or both attacking, or
    /// nothing happens. "Could block" is judged as for one block
    /// (evasion, "can't block", tapped), and for the number of creatures
    /// one may block, not for costs. The attackers stay blocked. Blockers
    /// that were removed from combat block anew, so "whenever [this]
    /// blocks" triggers for them; the simple change of what a creature
    /// blocks triggers nothing.
    ExchangeBlocks(Objects),
    /// Rules 701.19a / 614.8: "Regenerate [these]", each shield doing
    /// `then` right after it's used to regenerate its permanent ("... if it
    /// regenerates this way"): the permanent is `Objects::Triggering`, and
    /// "you", "this" and the targets are this effect's. Written with
    /// `Effect::regenerate_then` and `Effect::regenerate_and_when`.
    RegenerateThen {
        what: Objects,
        then: Box<Effect>,
    },
    /// "[Player] skips their next combat phase" (rules 500.11, 614.10,
    /// 614.10a: every step of it is skipped; each effect skips one), or
    /// "... this turn": one that doesn't begin this turn isn't skipped.
    /// Built with `Effect::skip_next_combat_phase` /
    /// `skip_next_combat_phase_this_turn`. (Saved before it could be limited
    /// to the turn, it was the player alone.)
    SkipNextCombatPhase(#[serde(deserialize_with = "skip_combat_phase_or_player")] SkipCombatPhase),
    /// "[These creatures enter] attacking the same player or planeswalker
    /// as [that creature]" (rules 702.49c, 508.4): attacking what the first
    /// object `like` denotes is (or, by last known information, was as it
    /// left the battlefield) attacking; 508.4a: not if that player has left
    /// the game or that planeswalker the battlefield.
    PutIntoCombatAttackingAs {
        what: Objects,
        like: Objects,
    },
    /// "[These creatures are / enter] attacking [that player]" (rule 508.4:
    /// the effect specifies the player; 508.4a-b: if that player has left
    /// the game, they aren't attacking).
    PutIntoCombatAttackingPlayer {
        what: Objects,
        player: PlayerRef,
    },
    /// "[These creatures are / enter] attacking [that player] or a
    /// planeswalker they control" (rule 508.4: the effect limits what they
    /// attack; 508.4a-b): each one's controller chooses among that player and
    /// the planeswalkers they control, never a battle.
    PutIntoCombatAttackingPlayerOrPlaneswalker {
        what: Objects,
        player: PlayerRef,
    },
    /// "[Those creatures] are now attacking that player" (rule 508.7, the
    /// new choice made by the effect): each of these creatures still
    /// attacking, if that player is an opponent of its controller (508.7c).
    /// It stays in combat, blocked if it was, and hasn't attacked again
    /// (508.7a); attack requirements and restrictions don't apply (508.7b).
    NowAttackingPlayer {
        what: Objects,
        player: PlayerRef,
    },
    /// "Choose a player or planeswalker [those creatures are] attacking.
    /// [This creature] is attacking that player or planeswalker" (rule
    /// 508.4): the first object `what` denotes attacks what this effect's
    /// controller chooses among the players and planeswalkers (never a
    /// battle) that `attackers` are attacking now; with none, it isn't
    /// attacking.
    PutIntoCombatAttackingSameAsOneOf {
        what: Objects,
        attackers: Objects,
    },
    /// "[These cards, as they're put onto the battlefield, are ...]" (rule
    /// 611.2e: "that creature is a black Zombie in addition to its other
    /// colors and types" applies as it enters, not after): registers the
    /// changes for the next time these objects enter the battlefield.
    EntersWith {
        what: Objects,
        changes: CharacteristicChanges,
    },
    /// "If a [filter] enters this way, it enters with N additional [kind]
    /// counters on it" (rules 614.1c, 122.6a): a replacement effect of the
    /// resolving spell or ability on the next time these cards enter the
    /// battlefield (written before the instruction that puts them there),
    /// applying only if the permanent matches `filter` as it would exist on
    /// the battlefield (614.12: "if a creature enters", so a noncreature
    /// artifact an effect makes a creature gets them). N is computed now
    /// (608.2h).
    EntersWithCounters {
        what: Objects,
        filter: ObjectFilter,
        counter: CounterKind,
        count: Amount,
    },
    /// "[These] enter with the number and kind of counters [`of`] had"
    /// (rules 614.1c, 122.6a), as it is or last was; written before the
    /// instruction that puts them onto the battlefield.
    EntersWithCountersOf {
        what: Objects,
        of: Objects,
    },
    /// "Choose an opponent" as the spell or ability resolves (rule 608.2d):
    /// the source's chosen player (607.2d; `PlayerRef::ChosenPlayer`,
    /// `ControllerFilter::ChosenPlayer`) from now on. `secretly`: only the
    /// chooser sees who it is (`GameObject::player_chosen_secretly_by`)
    /// until `Cost::RevealChosenPlayer` reveals it (701.20a).
    ChooseOpponent {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        secretly: bool,
    },
    /// "That player", in an ability these permanents have gained: they
    /// remember the player as the one chosen for them (`PlayerRef::
    /// ChosenPlayer`, rule 607.2d).
    RemembersPlayer {
        what: Objects,
        player: PlayerRef,
    },
    /// The objects the previous instruction put onto the battlefield are
    /// "put onto the battlefield with" the source (rule 607.2c), for its
    /// linked abilities (`Objects::LinkedToThis`,
    /// `ObjectFilter::linked_to_source`). Only games saved before results
    /// had names hold it: a card writes `Effect::Link`.
    LinkLastMoved,
    /// Rule 607.2: those of these objects that are on the battlefield are
    /// linked to this permanent ("the token", "that creature": its later
    /// abilities' `Objects::Linked`).
    Link(Objects),
    /// "[This creature] gains all activated abilities of [target] until end
    /// of turn" (rule 613.1f). Rule 607.5: linked abilities gained together
    /// are linked on the object that gains them (to its own exiled cards,
    /// choices and so on), and to nothing else.
    GainActivatedAbilities {
        what: Objects,
        from: Objects,
        /// "You may spend [blue] mana as though it were mana of any color to
        /// activate those abilities"
        /// (`ActivatedAbility::any_color_from`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        any_color_from: Option<crate::mana::Color>,
    },
    /// "Note the type of mana spent to pay this activation cost" (rule
    /// 607.2e): the source remembers it for its linked ability
    /// (`ManaProduce::NotedType`).
    NoteManaSpent,
    /// Records that the resolving ability's "do this only once each turn"
    /// action was done this turn (rule 603.2h).
    DoneOnceThisTurn,
    /// "After this phase, there is an additional combat phase" (500.8);
    /// with `only`, "only [attackers] can attack during that combat phase"
    /// (508.1c: a restriction on declaring attackers in that combat). Built
    /// with `Effect::additional_combat_phase` for a plain one.
    AdditionalCombatPhase {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        only: Option<ObjectFilter>,
    },
    /// "There is an additional beginning phase after this phase" (rule
    /// 500.8), untap, upkeep and draw steps, whoever's turn it is. Nothing
    /// during the ending phase (no phase follows it in the turn).
    AdditionalBeginningPhase,
    /// "After this main phase, there is an additional combat phase followed
    /// by an additional main phase" (rule 500.8: added directly after this
    /// main phase, the most recently created first; 505.1a: that main phase
    /// isn't a precombat one). Nothing outside a main phase. With
    /// `after_main_phase`, "after the [Nth] main phase this turn": once
    /// that one has ended, nothing. "That combat"
    /// (`DelayedAt::BeginningOfAddedCombat`) is the combat phase it adds.
    /// Built with `Effect::additional_combat_and_main_phase` for this one.
    AdditionalCombatAndMainPhase {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after_main_phase: Option<u32>,
    },
    /// "[Player] takes an extra turn after this one" (rule 500.7), with
    /// `rules` applying during that turn ("during that turn, power-up
    /// abilities can't be activated").
    ExtraTurn {
        player: PlayerRef,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        rules: Vec<crate::ability::StaticAbility>,
    },
    /// "After that turn, that player takes an extra turn" (rule 500.7),
    /// "that turn" being the player's next one: the extra turn is added
    /// directly after the next turn they actually take (614.10a: a skipped
    /// one isn't it).
    ExtraTurnAfterNextTurn(PlayerRef),
    /// "[Player] loses all counters" (rule 122.1: the counters a player
    /// has; poison is the only kind the engine keeps).
    LoseAllCounters(PlayerRef),
    /// "Increase / reduce [player]'s speed by N" (rules 702.179a-c): each
    /// player it denotes has their speed changed by `by`. Rule 702.179c:
    /// increasing no speed sets it to that value; reducing no speed does
    /// nothing. A reduction stops at `floor` ("this effect can't reduce
    /// their speed below 1") and never raises a speed already below it.
    ChangeSpeed {
        player: PlayerRef,
        by: i32,
        #[serde(default)]
        floor: u32,
    },
    /// "Starting with you, each player votes for ...", or secretly (rule
    /// 701.38, `mechanics::vote`): the votes are kept for the rest of the
    /// text (`Amount::Votes`, `Objects::MostVoted`). `step`: how far it has
    /// come. Built with `Effect::vote`, `vote_for_player` and such.
    Vote {
        on: crate::mechanics::vote::Ballot,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        secretly: bool,
        #[serde(default)]
        step: crate::mechanics::vote::VoteStep,
    },
    /// "For each [choice] vote, ..." (rule 701.38): once for each vote for
    /// the ballot's word or color at `choice`, "that player" being the
    /// voter. `Effect::for_each_vote`.
    ForEachVote {
        choice: usize,
        effect: Box<Effect>,
    },
    /// "The Ring tempts [player]" (rule 701.54a): they get an emblem named
    /// The Ring if they have none, it gains its next ability (701.54c), and
    /// they choose a creature they control to be their Ring-bearer. With
    /// `chosen` (engine-internal), the choice was made: it's the object the
    /// previous choice chose.
    RingTempts {
        player: PlayerRef,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        chosen: bool,
    },
    /// What the inherent ability of rad counters does (rule 729.1,
    /// `mechanics::rad_counters`): its controller mills a card for each rad
    /// counter they have, then for each nonland card milled this way loses 1
    /// life, "from radiation" (729.1a), and removes a rad counter.
    Radiation,
    /// Give the referenced players counters of a kind (rules 122.1, 122.6):
    /// poison counters (122.1f, 704.5c; `Effect::poison_counters`), energy
    /// counters (107.14: "you get {E}{E}"; `Effect::energy`), `count`
    /// computed as it resolves (608.2h: "a number of poison counters equal
    /// to ..."). Saved as `PoisonCounters` with no kind before other kinds
    /// were kept, it loads as poison counters (and a plain number, as
    /// states saved before it was an `Amount` have it, still reads as
    /// `Fixed`).
    #[serde(alias = "PoisonCounters")]
    PlayerCounters {
        player: PlayerRef,
        #[serde(default = "CounterKind::poison")]
        counter: CounterKind,
        #[serde(deserialize_with = "crate::effect::amount_or_number")]
        count: Amount,
    },
    /// Remove up to `count` counters of a kind from each referenced player
    /// (rule 122.1); paying energy is removing energy counters (107.14:
    /// "pay {E}{E}", `Effect::pay_energy`). "That many" afterwards
    /// (its number (`Amount::named`)) is how many were removed.
    RemovePlayerCounters {
        player: PlayerRef,
        counter: CounterKind,
        count: Amount,
    },
    /// "Double the number of [kind] counters [player] has", or of each kind
    /// with no `counter` (rule 701.10e): each player gets as many more as
    /// they have.
    DoublePlayerCounters {
        player: PlayerRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        counter: Option<CounterKind>,
    },
    /// "[Player] loses the game" (rules 104.3a, 104.3e).
    LoseGame {
        player: PlayerRef,
    },
    /// "[Player] wins the game" (rule 104.2b): each of their opponents
    /// leaves the game, unless one of them has "your opponents can't win
    /// the game" (101.1); "you can't lose the game" alone doesn't stop it.
    /// Written with `Effect::win_the_game()` for "you win the game".
    WinGame {
        player: PlayerRef,
    },
    /// "The game is a draw" (rule 104.4c).
    DrawGame,
    /// "Restart the game, leaving in exile [cards]. Then [instructions]"
    /// (rules 104.6, 728): the game ends with no winner, loser or draw and
    /// its players start a new one (rule 103), the effect's controller
    /// first (728.1a), with every card involved in it, owned as before
    /// (728.2), except the cards in exile `leaving_in_exile` matches,
    /// which stay in exile. `then` is followed just before the new game's
    /// first untap step (728.4), "those cards" (`Name::KEPT`) being
    /// the cards left in exile. Built with `Effect::restart_game`.
    RestartGame {
        leaving_in_exile: ObjectFilter,
        then: Box<Effect>,
    },
    /// "It becomes day" / "it becomes night" (rule 732.1; build it with
    /// `Effect::becomes_day` / `becomes_night`).
    SetDayNight(crate::mechanics::day_night::DayNight),
    /// "As this creature enters, [...]. Its base power becomes [N] and its
    /// base toughness becomes [N]" (rule 208.2b), in an
    /// `StaticAbility::AsEntersEffect`: they're its own, so a copy of it has
    /// them too (707.2).
    EntersWithPowerToughness {
        power: Amount,
        toughness: Amount,
    },
    /// "[Objects] [have / get] base power and toughness N/N" with N computed
    /// as the effect applies (rule 613.4b, layer 7b); no duration: it lasts
    /// while the object stays on the battlefield. `None` leaves that value
    /// alone: "[its] base power becomes N" sets only the power. Built with
    /// `Effect::set_base_power_toughness` / `Effect::set_base_power`.
    SetBasePowerToughness {
        what: Objects,
        /// (A plain `Amount`, as states saved before it was optional have
        /// it, reads as `Some`.)
        #[serde(default)]
        power: Option<Amount>,
        #[serde(default)]
        toughness: Option<Amount>,
        /// "Until end of turn" (rule 611.2a: as long as the effect says);
        /// otherwise it lasts while the object stays on the battlefield.
        #[serde(default)]
        until_end_of_turn: bool,
    },
    /// "You may tap X untapped [filter] you control" (rule 107.3f: an X
    /// the text doesn't define is chosen by the controller, here as the
    /// effect resolves): the controller chooses any number of them, they
    /// become tapped, and X is its number (`Amount::named`).
    TapAnyNumber {
        filter: ObjectFilter,
    },
    /// "[Player] casts [the card] [without paying its mana cost] if able"
    /// (rules 608.2g, 118.8c): the player must cast it while this resolves
    /// unless they can't. With `optional`, "[player] may cast [the card]"
    /// (608.2g: an effect allows casting during resolution): they may
    /// decline. Its number (`Amount::named`) is then 1 if it was cast, else 0 ("if
    /// you don't, ...").
    CastIfAble {
        what: Objects,
        player: PlayerRef,
        free: bool,
        #[serde(default)]
        optional: bool,
        /// "If that spell would be put into a graveyard, exile it instead"
        /// (rules 614.1a, 400.7h: it applies to the spell the card becomes).
        #[serde(default)]
        exiled_instead_of_graveyard: bool,
        /// "By paying [cost] / by [doing something] rather than [paying] its
        /// mana cost" (rule 118.9: an alternative cost the effect allows;
        /// miracle's trigger, 702.94a): it may be cast only that way.
        #[serde(
            default,
            deserialize_with = "offered_or_mana_cost",
            skip_serializing_if = "Option::is_none"
        )]
        cost: Option<OfferedCost>,
        /// "And mana of any type can be spent to cast that spell" (rule
        /// 609.4b: only how its cost may be paid changes).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        any_mana: bool,
        /// "It costs {N} less to cast this way" (rules 601.2f, 118.7a: a
        /// reduction of its generic mana).
        #[serde(default, skip_serializing_if = "crate::effect::is_zero")]
        less: u32,
        /// "Cast it transformed" (rules 712.8a, 712.6b): the spell is put
        /// on the stack with its back face up (only a transforming
        /// double-faced card can be; `Effect::cast_transformed`).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        transformed: bool,
        /// "Cast that card face down as a 2/2 creature spell" (rule 708.4;
        /// `FaceDown::UntilItActs`; `Effect::cast_face_down`).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        face_down: bool,
        /// "If that spell's mana value is N or less" (rule 601.2b-c: judged
        /// as the spell is proposed, by the face or Adventure cast, 716.3,
        /// not by the card, which may be face down in exile, 406.3a). N is
        /// determined as this effect applies (608.2h: "less than or equal
        /// to the damage dealt" is `Amount::EventAmount`). (A plain number,
        /// as states saved before it was an `Amount` have it, still reads
        /// as `Fixed`.)
        #[serde(
            default,
            deserialize_with = "option_amount_or_number",
            skip_serializing_if = "Option::is_none"
        )]
        spell_max_mana_value: Option<Amount>,
        /// "If it's an instant spell" / "a creature spell from among them"
        /// (rules 601.2b-c, 601.3: judged on the spell as proposed — the
        /// half of a split card, 709.3, the face of a modal double-faced
        /// card, 712.9, or the Adventure, 716.3, chosen — not on the
        /// card): only a spell matching this may be cast. Fixed as this
        /// effect applies (608.2h).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spells: Option<ObjectFilter>,
    },
    /// "[Player] plays [that card] if able" (rules 701.18b, 608.2g): the
    /// player must play it while this resolves unless they can't, as a land
    /// (on their turn, as one of their land plays, 305.2-305.3) or cast as
    /// a spell, paying its costs, whichever the card allows. Its number
    /// (`Amount::named`) is then 1 if it was played.
    PlayIfAble {
        what: Objects,
        player: PlayerRef,
        /// Without paying its mana cost (rule 118.9).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        free: bool,
        /// "You may play it": the player may decline.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
        /// "While doing so, the player can activate mana abilities only if
        /// they're from [these] and only if mana they produce is spent to
        /// [play it]": judged for that player as "you".
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mana_from: Option<ObjectFilter>,
    },
    /// "Copy [these cards]. Cast the copies if able [without paying their
    /// mana costs]" (rules 707.12, 608.2g: cast while this resolves; 118.9):
    /// the controller casts each copy one at a time, choosing which next,
    /// unless it can't be cast; one not cast ceases to exist (704.5e).
    CastCopiesIfAble {
        what: Objects,
        free: bool,
    },
    /// "[You] play [that land card]" while this resolves (rules 701.18a,
    /// 305.1): the controller puts it onto the battlefield as their land
    /// play (305.2a: it counts toward the lands played this turn); ignored
    /// if it isn't their turn or they can't play another land (305.2b,
    /// 305.3), or it isn't a land card. Its number (`Amount::named`) is 1 if it was
    /// played. "You may play it" is this under `Optional`; for a card that
    /// may also be a spell, `CastIfAble` casts it.
    PlayLand(Objects),
    /// Rules 702.99a-b: "exile this card encoded on [the first creature of
    /// `on` on the battlefield]": the resolving spell, if it's represented
    /// by a card (not a copy), is exiled and encoded on that creature;
    /// nothing happens if there's none. Cipher's instruction
    /// (`mechanics::cipher`).
    Encode {
        on: Objects,
    },
    /// "You may copy [the card]. If you do, you may cast the copy [without
    /// paying its mana cost]" (rules 707.12 / 112.1b): the copy is created
    /// in the card's zone and may be cast while this resolves (608.2g);
    /// a copy that isn't cast ceases to exist. Rule 707.12a: an effect
    /// making several copies uses one per copy, each asked separately.
    CastCopyOf {
        what: Objects,
        free: bool,
        /// "That copy costs {N} less to cast" (rules 601.2f, 118.7a: a
        /// reduction of its generic mana).
        #[serde(default, skip_serializing_if = "crate::effect::is_zero")]
        less: u32,
        /// "By paying [cost] rather than paying its mana cost" (rule
        /// 118.9): it may be cast only that way.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cost: Option<OfferedCost>,
    },
    /// "Choose a card name that hasn't been chosen from among [these].
    /// Create a copy of the card with the chosen name. You may cast the
    /// copy" (rule 707.13): what's been chosen is kept for this object
    /// (400.7); with every name chosen, nothing happens. The cards are named
    /// by oracle id, and the game's card table has them.
    CastCopyOfCardNotYetChosen {
        among: Vec<crate::card::OracleId>,
    },
    /// "You may create a copy of the card with the noted name. You may cast
    /// the copy without paying its mana cost" (rule 707.13): the name noted
    /// for the source as it was put onto the battlefield
    /// (`FaceDown::NotedSpell`), as it last existed (608.2h); none noted,
    /// nothing happens.
    CastCopyOfNotedCard,
    /// "Create a copy of this object in exile. You may cast the copy without
    /// paying its mana cost" (rules 702.192a, 707.12), of the spell named: as
    /// it is, or as it last existed, wherever its card is now.
    CastCopyInExile(Objects),
    /// `doing` with each of these objects (`Name::IN_TURN` in it), one at a
    /// time in the order the controller chooses (rule 607.3: an
    /// instruction about "the exiled card" is followed for each, if there are
    /// several).
    OneByOne {
        what: Objects,
        doing: Box<Effect>,
        /// Which one is next has been chosen.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        chosen: bool,
    },
    /// "Create a copy of the card named [name]. You may cast the copy" (rule
    /// 707.13): created outside the game from the card's Oracle text, and
    /// cast, if at all, as this resolves (608.2g), for its costs. The card is
    /// then one chosen for this object.
    CastCopyOfCard {
        card: crate::card::OracleId,
    },
    /// "Copy [these cards]. You may cast any number of spells with total
    /// mana value N or less from among the copies without paying their mana
    /// costs" (rules 707.12, 118.9; 608.2g: cast while this resolves). The
    /// controller casts them one at a time, in the order they choose; a copy
    /// not cast ceases to exist (707.12, 704.5e).
    CastCopiesWithTotalManaValue {
        what: Objects,
        max_total: Amount,
    },
    /// "Copy [these cards]. You may cast up to N of the copies without
    /// paying their mana costs" (rules 707.12, 118.9; 608.2g: cast while
    /// this resolves): one at a time, in the order the controller chooses;
    /// a copy not cast ceases to exist (707.12). With `paying_costs`, "you
    /// may cast any number of the copies": their costs are paid (601.2f-h,
    /// 707.12). "Any number" is `max: u32::MAX`. Built with
    /// `Effect::cast_copies_free` / `Effect::cast_copies_paying`.
    CastCopiesUpTo {
        what: Objects,
        max: u32,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        paying_costs: bool,
    },
    /// "Discard it" / "discard those cards": these cards are discarded from
    /// their owners' hands (rule 701.9a).
    DiscardObjects(Objects),
    /// "Each [player] discards a card or sacrifices a permanent", once
    /// they've chosen them: the permanents among these are sacrificed and the
    /// cards in a hand discarded, all at once (rules 101.4, 701.9a, 701.21a).
    /// The result is what they became, in whichever zone.
    SacrificeOrDiscard(Objects),
    /// "[Player]'s life total becomes N" (rule 119.5): they gain or lose
    /// the difference.
    SetLifeTotal {
        player: PlayerRef,
        amount: Amount,
    },
    /// "[These permanents] become(s) prepared" (rule 723.3a): each that has
    /// a prepare spell and isn't prepared already gets the designation, and
    /// its controller creates the copy of its prepare spell in exile that
    /// they may cast (723.3c).
    BecomePrepared(Objects),
    /// "[It] becomes unprepared" (rule 723.3b): the designation is removed,
    /// and the copy in exile ceases to exist (723.3c).
    Unprepare(Objects),
    /// "Choose a creature type" as the spell or ability resolves (rule
    /// 608.2d): the controller names one, which becomes the source's chosen
    /// type for its instructions referring to "the chosen type" (rule
    /// 607.2d: linked to this choice; `ObjectFilter::chosen_type`).
    ChooseCreatureType,
    /// "[Secretly] choose Human, Merfolk, or Goblin" as the spell or ability
    /// resolves (rule 608.2d): the controller names one of `among`, which
    /// becomes the source's chosen type (607.2d, like `ChooseCreatureType`).
    /// `secretly`: only the chooser sees the choice
    /// (`GameObject::chosen_secretly_by`) until a cost or effect reveals
    /// it (701.20a, `Cost::RevealChosenCreatureType`). Builders
    /// `Effect::choose_creature_type_among`,
    /// `Effect::choose_creature_type_secretly`.
    ChooseCreatureTypeAmong {
        among: Vec<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        secretly: bool,
    },
    /// "Choose a creature type other than [Wall]" as the spell or ability
    /// resolves (rules 608.2d, 205.3m): as `ChooseCreatureType`, but none
    /// of these. Builder `Effect::choose_creature_type_other_than`.
    ChooseCreatureTypeOtherThan(Vec<String>),
    /// "Choose a [land / nonland] card name" as the spell or ability
    /// resolves (rules 608.2d, 201.4 / 201.4a): the controller names one
    /// (`kind` is `CardName`, `NonlandCardName` or `LandCardName`), which
    /// becomes the source's chosen name for its abilities referring to "the
    /// chosen name" (607.2d; `ObjectFilter::chosen_name`).
    ChooseCardName(crate::ability::EnterChoiceKind),
    /// "Choose a card type" as the spell or ability resolves (rules 608.2d,
    /// 205.2a): the controller chooses one of the card types, which becomes
    /// the source's chosen card type for its instructions referring to "the
    /// chosen type" (rule 607.2d; `ObjectFilter::chosen_card_type`).
    ChooseCardType,
    /// "Choose a permanent type" as the spell or ability resolves (rules
    /// 608.2d, 110.4): as `ChooseCardType`, among the six permanent types.
    ChoosePermanentType,
    /// "Choose creature or land" as the spell or ability resolves (rules
    /// 608.2d, 205.2a): as `ChooseCardType`, among these types.
    ChooseCardTypeAmong(Vec<CardType>),
    /// "Choose a color" as the spell or ability resolves (rules 608.2d,
    /// 105.1): the controller chooses one of the five colors, which becomes
    /// the source's chosen color for its instructions referring to "the
    /// chosen color" / "that color" (rule 607.2d; `ObjectFilter::chosen_color`,
    /// `CharacteristicChanges::set_chosen_color`).
    ChooseColor,
    /// "Choose left or right" as the spell or ability resolves (rule
    /// 608.2d): the chooser picks a direction around the table, which
    /// becomes the source's last chosen direction for its linked ability
    /// (607.2d; `Restriction::AttacksOnlyInChosenDirection`). With
    /// two players the next player in either direction is the other one, so
    /// what follows reads no direction.
    ChooseDirection,
    /// Engine-internal: the direction picked for `ChooseDirection`.
    DirectionChosen(crate::object::Direction),
    /// "The color or colors of your choice" as the spell or ability
    /// resolves (rules 608.2d, 105.3): the chooser picks one or more of the
    /// five colors; a `Continuous` effect that follows with
    /// `set_chosen_color` makes its objects exactly those colors (fixed
    /// then, 611.2c).
    ChooseColors,
    /// "Note [amount]" (rule 607.2e: noted information): the number is
    /// noted for the source, read back by its linked abilities as
    /// `Amount::ChosenNumber` ("the last noted life total for this
    /// enchantment"). Computed as it resolves (608.2h); never below 0.
    NoteNumber(Amount),
    /// "Note one of [its] creature types that hasn't been noted for this"
    /// (rules 607.2e, 205.3m): the controller picks one of the creature types
    /// of this object (as it last existed, 608.2h) not yet noted for the
    /// source, which keeps it (`GameObject::noted_types`); none
    /// left, nothing. How many are noted is
    /// `Quantity::NotedCreatureTypes`.
    NoteCreatureTypeOf(Objects),
    /// "Choose 1, 2, or 3 at random": a number from `min` to `max` picked
    /// with `state.rng`, nobody choosing; it becomes the source's last
    /// chosen number like `ChooseNumber`'s (607.2d; `Amount::ChosenNumber`).
    ChooseNumberAtRandom {
        min: u32,
        max: u32,
    },
    /// "Choose a number between `min` and `max`" as it resolves (rule
    /// 608.2d): it becomes the source's last chosen number (607.2d;
    /// `Amount::ChosenNumber`). `max` is computed then ("up to X, but no
    /// more than would make the total greater than seven"); never below
    /// `min`. With no `max`, any number from `min` up ("an amount of damage
    /// of your choice"; rule 107.1: a number is an integer, so no upper
    /// bound). (A plain number, as states saved before it was an `Amount`
    /// have it, still reads as `Fixed`.)
    ChooseNumber {
        min: u32,
        #[serde(default, deserialize_with = "optional_amount_or_number")]
        max: Option<Amount>,
    },
    /// "Each [player] secretly chooses a number. Then those numbers are
    /// revealed" (rules 608.2d, 101.4; "hides at least one item, then all
    /// players reveal them simultaneously"): each player `players` denotes,
    /// in turn order, chooses a number from `min` to `max` (with no `max`,
    /// any number from `min` up) that only they see until the last has
    /// chosen. While "that player" is bound (`ForEachPlayer`),
    /// `Amount::ChosenNumber` is the number that player chose.
    SecretlyChooseNumbers {
        players: PlayerRef,
        min: u32,
        #[serde(default, deserialize_with = "optional_amount_or_number")]
        max: Option<Amount>,
        /// "... that hasn't been chosen": none of the numbers this chose for
        /// the source before (rule 607.2d; `GameObject::numbers_chosen`),
        /// and nothing happens with none left. It needs a `max`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        not_chosen_before: bool,
        /// "Then [a player] guesses which number you chose, then you reveal
        /// it."
        #[serde(default, skip_serializing_if = "Option::is_none")]
        guess: Option<Box<NumberGuess>>,
        /// Engine-internal: how many of them have been asked (0 in a card's
        /// text).
        #[serde(default, skip_serializing_if = "crate::event::is_zero_usize")]
        asked: usize,
    },
    /// "Each player secretly chooses [an object] and [an object]. Then those
    /// choices are revealed" (rules 608.2d, 101.4): each player `players`
    /// denotes, in turn order, chooses one object matching each filter, in
    /// which "that player" is the one choosing; nobody sees any of it until
    /// the last has chosen. All the objects chosen, each once, are its
    /// result (`Objects::named`).
    SecretlyChooseObjects {
        players: PlayerRef,
        filters: Vec<ObjectFilter>,
    },
    /// "For each player, choose friend or foe" (rule 608.2d): the
    /// controller chooses one for each player, in turn order; "each friend"
    /// is then `PlayerRef::EachFriend` and "each foe" `PlayerRef::EachFoe`,
    /// for the rest of this resolution only. Written with
    /// `Effect::friend_or_foe(..)`.
    ChooseFriendOrFoe {
        /// Engine-internal: how many players have been chosen for (0 in a
        /// card's text).
        #[serde(default, skip_serializing_if = "crate::event::is_zero_usize")]
        asked: usize,
    },
    /// "[Players] bid life. [The first] starts the bidding with a bid of
    /// [`opening`]. In turn order, each player may top the high bid. The
    /// bidding ends if the high bid stands. The high bidder loses life
    /// equal to the high bid [and `then`]" (rules 608.2d, 101.4): the
    /// players `players` denotes, each once, the first of them opening. It's
    /// a loss of life, not a payment (119.4), so a bid may be more life than
    /// its bidder has. `then` is followed with the high bidder as "that
    /// player".
    BidLife {
        players: Vec<PlayerRef>,
        /// The opening bid ("a bid of any number": the
        /// `Amount::ChosenNumber` of an `Effect::ChooseNumber` before it).
        #[serde(deserialize_with = "amount_or_number")]
        opening: Amount,
        then: Box<Effect>,
    },
    /// "[The] basic land type of your choice" as it resolves (rules 608.2d,
    /// 305.6): it becomes the source's chosen type, as a chosen creature
    /// type is (`ObjectFilter::chosen_type`); a `Continuous` effect that
    /// follows with `set_chosen_type` sets its land type then (305.7,
    /// fixed as it's created, 611.2c).
    ChooseBasicLandType,
    /// "Choose a land type" (rules 608.2d, 205.3i: any of them, basic or
    /// not): the source's chosen type, as for `ChooseBasicLandType`.
    ChooseLandType,
    /// "Choose a planeswalker type" (rules 608.2d, 205.3j): the source's
    /// chosen type, as for `ChooseBasicLandType`.
    ChoosePlaneswalkerType,
    /// "Choose a nonbasic land type" (rules 608.2d, 205.3i, 305.6): as
    /// `ChooseLandType`, but for Plains, Island, Swamp, Mountain and Forest.
    ChooseNonbasicLandType,
    /// "Choose a [land type] and a basic land type": the second type
    /// (`CharacteristicChanges::set_second_chosen_type`).
    ChooseSecondBasicLandType,
    /// "[Player] may [have you] ..." / "[player] chooses ...": the choices
    /// `effect` offers (a "may" — `Optional` — or a "your choice of" —
    /// `ChoiceOf`) are made by the first player `chooser` denotes rather
    /// than the controller (rule 608.2d: the player the effect names makes
    /// the choice as it resolves; 700.2e likewise for a mode another player
    /// chooses). Everything else about `effect` is unchanged ("you" is
    /// still its controller).
    ChosenBy {
        chooser: PlayerRef,
        effect: Box<Effect>,
    },
    /// One answer of `Effect::guesses` ("[player] guesses whether ..."): that
    /// it's so (`yes`) or not. Then `then`, whose choices are again its
    /// controller's.
    Guess {
        yes: bool,
        /// What it's guessed to be, or not ("whether the top card of your
        /// library is the chosen kind"), when the guess says.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        about: Option<Box<ObjectFilter>>,
        then: Box<Effect>,
    },
    /// "Choose land or nonland" (rule 608.2d), one of the options of a
    /// `ChoiceOf`: known by the kind it names, then `then`.
    ChooseKind {
        kind: Box<ObjectFilter>,
        then: Box<Effect>,
    },
    /// Engine-internal: the player making `ChosenBy`'s choices from here
    /// on (`None`: the usual one again).
    BindChooser(Option<PlayerId>),
    /// "[Player] [does it]" (rule 608.2c: the instruction names who
    /// performs it): "target player puts a +1/+1 counter on each creature
    /// they control": the counters `effect` puts are put by the first
    /// player `player` denotes (rule 122.6; for "whenever you put
    /// counters"), and that player makes its choices (608.2d). "You" is
    /// still its controller. Written with `Effect::performed_by`. Naming
    /// several players ("each player returns ... from their graveyard to the
    /// battlefield"), each performs their own part: a permanent is put onto
    /// the battlefield by the player who controls it.
    PerformedBy {
        player: PlayerRef,
        effect: Box<Effect>,
    },
    /// Engine-internal: the player performing the instructions from here
    /// on (`Effect::PerformedBy`; `None`: the controller again).
    BindPerformer(Option<PlayerId>),
    /// Engine-internal: the several players performing the instructions
    /// from here on (`Effect::PerformedBy`; empty: none do).
    BindPerformers(Vec<PlayerId>),
    /// Engine-internal (rules 614.1a, 121.6b): a replacement effect's
    /// instructions, followed in the replacement's own context (its
    /// controller and source, "that player", the effects already applied)
    /// as part of the resolution whose event it replaced, so they may ask
    /// for choices; the resolution's context comes back after them
    /// (`RestoreContext`).
    InContext {
        ctx: Box<crate::state::ResolutionContext>,
        effect: Box<Effect>,
    },
    /// Engine-internal: the context `InContext` set aside.
    RestoreContext(Box<crate::state::ResolutionContext>),
    /// "[A / N] random [filter] card(s) from among [objects]": `count` of
    /// the objects `among` denotes that match the filter, chosen at random
    /// with the game's random number generator (no player chooses; rule
    /// 608.2d's choices are the players' own), become its
    /// result (`Objects::named`).
    ChooseAtRandom {
        among: Objects,
        filter: ObjectFilter,
        count: u32,
    },
    /// "[`from`] deals damage equal to [amount] divided as [the chooser]
    /// chooses among any number of [`among`]" (rules 608.2d, 120.3): the
    /// controller (or the player a surrounding `ChosenBy` names: "as its
    /// controller chooses") divides it among untargeted objects as it
    /// resolves, each chosen one getting at least 1; with none, nothing is
    /// dealt.
    DivideDamage {
        from: Objects,
        among: Objects,
        amount: Amount,
    },
    /// "Distribute N [kind] counters among any number of [filter]" (rule
    /// 608.2d: the controller chooses the division as the effect resolves,
    /// among untargeted objects, each chosen one getting at least one; with
    /// no such object nothing happens). The objects that got counters are
    /// its result (`Objects::named`) afterwards.
    DistributeCounters {
        among: ObjectFilter,
        counter: CounterKind,
        count: Amount,
    },
    /// "[Continuous effects `effect` creates] until [the card `card`
    /// denotes] is cast" (rule 611.2a: an effect lasts as long as stated):
    /// the inner effect's "until end of turn" effects last instead until
    /// that card is cast (as that object; rule 400.7: once it has moved
    /// elsewhere it's a new object that is never cast, so they last).
    /// The inner effect must not ask for choices.
    UntilCast {
        card: Objects,
        effect: Box<Effect>,
    },
    /// "Until end of turn, you may [...]": the controller (or each player
    /// `player` denotes: "that player may ... spells they cast this turn
    /// cost {2} more") has these static abilities until the turn ends (rule
    /// 113.1b: an ability a player has, granted by an effect; "you" in them
    /// is that player; 611.2a: it lasts as long as stated, ending in the
    /// cleanup step, 514.2; 611.2c: it modifies the rules of the game, so
    /// it applies to objects that weren't there when it began). Built with
    /// `Effect::grant_player_abilities(..)` / `grant_player_abilities_to(..)`.
    GrantPlayerAbilities {
        #[serde(
            default = "PlayerRef::controller",
            skip_serializing_if = "PlayerRef::is_controller"
        )]
        player: PlayerRef,
        abilities: Vec<crate::ability::Ability>,
        /// The objects the abilities say something of ("target creature
        /// can't block this turn"), as `ObjectFilter::them()` in them; none
        /// left, no effect. Built with `Effect::rule_about(..)`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        about: Option<Objects>,
    },
    /// "[These permanents] connive [N]" (rules 701.50a, 701.50d): each
    /// permanent's controller draws N cards, discards N cards, then puts a
    /// +1/+1 counter on it for each nonland card discarded. Rule 701.50b: a
    /// permanent that has left the battlefield connives by its last known
    /// information (its last controller draws and discards; it gets no
    /// counters). Rule 701.50c: several connive one at a time, their
    /// controllers in APNAP order. Rule 701.50e: connive 0 is no connive.
    Connive {
        what: Objects,
        count: Amount,
    },
    /// Engine-internal: one permanent connives (rule 701.50c), after
    /// replacement effects on its conniving (614.1a).
    ConniveOne {
        object: crate::ids::ObjectId,
        player: PlayerId,
        count: u32,
    },
    /// Engine-internal: the counters for the nonland cards just discarded,
    /// and the connive event (rule 701.50f).
    ConniveFinish {
        object: crate::ids::ObjectId,
        player: PlayerId,
    },
    /// "[These permanents] explore" (rule 701.44a): each permanent's
    /// controller reveals the top card of their library; a land card goes
    /// to their hand; otherwise they put a +1/+1 counter on the exploring
    /// permanent (if it's still on the battlefield, 400.7) and may put the
    /// revealed card into their graveyard. Rule 701.44c: a permanent that
    /// has left the battlefield explores by its last known information.
    /// Several explore one at a time, in the order their controllers choose
    /// (701.44d). Builders `Effect::explore()` (this permanent)
    /// and `Effect::explores(..)`.
    Explore {
        what: Objects,
    },
    /// Engine-internal: the permanents still to explore, each with who
    /// controls it: the next one is chosen, and explores (rule 701.44d).
    ExploreEach(Vec<(crate::ids::ObjectId, PlayerId)>),
    /// Engine-internal: one permanent explores (rule 701.44a), after the
    /// replacement effects on its exploring (614.1a).
    ExploreOne {
        object: crate::ids::ObjectId,
        player: PlayerId,
    },
    /// Engine-internal: the reveal and what follows it (rule 701.44a).
    ExploreReveal {
        object: crate::ids::ObjectId,
        player: PlayerId,
    },
    /// Engine-internal: the explore event (rule 701.44b), `revealed` the
    /// card revealed (if the library had one) and `land` whether it was a
    /// land card.
    ExploreFinish {
        object: crate::ids::ObjectId,
        player: PlayerId,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        revealed: Option<crate::ids::ObjectId>,
        #[serde(default)]
        land: bool,
    },
    /// "Clash with an opponent" (rule 701.30b: choose an opponent; you and
    /// that opponent each clash; in a two-player game, the opponent). Each
    /// reveals the top card of their library at the same time (701.30c),
    /// then, in APNAP order, each chooses whether to put it on the bottom
    /// of their library (`EffectChoice::TopOrBottom` with `clash`); a player
    /// wins if their card's mana value is greater than every other card
    /// revealed (701.30d). Once it ends, each clashing player's
    /// `GameEvent::Clashed` is recorded, which "if you win"
    /// (`Condition::won_clash()`) and "whenever you clash" read. It moves
    /// nothing the instructions around it refer to. Builder
    /// `Effect::clash()` (`mechanics::clash`).
    Clash,
    /// "Exile [it] haunting target creature" (rules 702.55a-b): these
    /// cards are exiled, each then haunting the object `haunted` names (the
    /// haunt ability's target, `SourceRelation::HauntedByIt`). Built by the
    /// haunt builders (`mechanics::haunt`).
    ExileHaunting {
        what: Objects,
        haunted: Objects,
    },
    /// Rule 702.72c: the cards these objects are (exiled by a champion
    /// ability just now) are championed by the source: records
    /// `GameEvent::Championed` for each. Part of the champion builder
    /// (`mechanics::champion`), not written on cards; changes nothing the
    /// next instructions refer to.
    Championed(Objects),
    /// Engine-internal: `player` decides where to put `card`, the card they
    /// revealed clashing (rule 701.30c).
    ClashPlace {
        player: PlayerId,
        card: crate::ids::ObjectId,
    },
    /// Engine-internal: the clash ends (rule 701.30d): each of `players`
    /// clashed, `winner` won.
    ClashFinish {
        players: Vec<PlayerId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        winner: Option<PlayerId>,
    },
    /// "[Player] discovers N" (rule 701.57a): exile cards from the top of
    /// their library until they exile a nonland card with mana value N or
    /// less; they may cast it without paying its mana cost if the resulting
    /// spell's mana value is N or less; if they don't cast it, it goes to
    /// their hand; the rest go to the bottom in a random order. N is
    /// computed as it begins (608.2h). Afterwards its result (`Objects::named`) is the
    /// discovered card (701.57c: as it was in exile, by last known
    /// information) and its number (`Amount::named`) is 1 if there was one, else 0.
    /// Builder `Effect::discover(..)`.
    Discover {
        player: PlayerRef,
        n: Amount,
    },
    /// Engine-internal: the cards are exiled (`ctx.last_moved`); find the
    /// discovered card and offer to cast it (rule 701.57a).
    DiscoverHit {
        player: PlayerId,
        n: u32,
    },
    /// Engine-internal: the discover event (rule 701.57b).
    DiscoverFinish {
        player: PlayerId,
        n: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        card: Option<crate::ids::ObjectId>,
    },
    /// "Suspect [these creatures]" (rule 701.60a: each becomes suspected;
    /// 701.60d: one already suspected can't become suspected again) or,
    /// with `suspected: false`, "[it] is no longer suspected".
    Suspect {
        what: Objects,
        suspected: bool,
    },
    /// "[These creatures] are no longer goaded" (rule 701.15b): the effects
    /// that goaded them no longer do. A static ability saying one is goaded
    /// goes on applying (611.3a).
    NoLongerGoaded(Objects),
    /// "Harness [this permanent]" (rule 701.64a): "If this permanent isn't
    /// harnessed, it becomes harnessed."
    Harness(Objects),
    /// "[It] becomes renowned" (rule 702.112a; 702.112b: only permanents
    /// can become renowned, and one already renowned stays so).
    BecomeRenowned(Objects),
    /// "Monstrosity N" (rule 701.37a): "If this permanent isn't monstrous,
    /// put N +1/+1 counters on it and it becomes monstrous"; N computed as
    /// it resolves (the activation's X for "monstrosity X", 701.37c).
    /// Otherwise nothing happens. Built by `Ability::monstrosity`.
    Monstrosity {
        what: Objects,
        n: Amount,
    },
    /// "[This Case] becomes solved" (rule 720.3a; 720.3b: only permanents
    /// can become solved, and one already solved stays so).
    BecomeSolved(Objects),
    /// "[It] becomes saddled until end of turn" (rule 702.171a, the saddle
    /// ability's effect; 702.171b: only permanents become saddled, and stay
    /// so until the end of the turn or until they leave the battlefield).
    BecomeSaddled(Objects),
    /// "[These permanents] phase out" (rule 702.26b), with what's attached
    /// to them (702.26g); `cant_phase_in`, how long they then can't phase
    /// in (until it ends they skip phasing in during the untap step,
    /// 702.26a). (The `cant_phase_in_until_end_of_your_next_turn` flag of
    /// states saved before it was a duration still reads: `true` is
    /// `UntilEndOfYourNextTurn`.)
    PhaseOut {
        what: Objects,
        #[serde(
            default,
            alias = "cant_phase_in_until_end_of_your_next_turn",
            deserialize_with = "cant_phase_in_or_flag",
            skip_serializing_if = "Option::is_none"
        )]
        cant_phase_in: Option<CantPhaseIn>,
    },
    /// "[These permanents] phase out until this leaves the battlefield"
    /// (rule 702.26b): they phase in immediately after the source leaves,
    /// not during the untap step (702.26a). `tapped`: "tap [them] as they
    /// phase in this way". If the source has left already, nothing happens
    /// (611.2b).
    PhaseOutUntilSourceLeaves {
        what: Objects,
        #[serde(default)]
        tapped: bool,
    },
    /// "Simultaneously, all phased-out [phase_in] phase in and [phase_out]
    /// phase out" (rules 702.26b-c). `phase_in` is judged on the phased-out
    /// permanents as they'd be phased in ("that permanent phases in" names it
    /// there, `Predicate::Is`); one that phased out indirectly
    /// comes back only with its host (702.26g).
    PhaseInAndOut {
        phase_in: ObjectFilter,
        phase_out: Objects,
    },
    /// The controller has bent this element (`GameEvent::Bent`): as the
    /// earthbend's delayed triggered ability is created (rule 701.66b), as
    /// a firebending ability resolves (702.189b). Part of those keyword
    /// actions' builders, not written on cards.
    Bent(crate::event::Bending),
    /// The player foraged (`GameEvent::Foraged`, rule 701.61a): follows a
    /// forage paid as a cost as something resolves
    /// (`ResolutionCost::Forage`); not written on cards.
    Foraged {
        player: PlayerRef,
    },
    /// The player investigated (`GameEvent::Investigated`, rule 701.16a):
    /// follows the Clue the investigation created. Part of the investigate
    /// builders (`mechanics::investigate`), not written on cards.
    Investigated {
        player: PlayerRef,
    },
    /// The controller gave a gift (`GameEvent::GaveGift`, rule 702.174c):
    /// after the gift's effect, as an instant or sorcery whose gift was
    /// promised resolves or a permanent's gift triggered ability resolves.
    /// Part of the gift builder (`mechanics::gift`), not written on cards.
    GaveGift,
    /// The source remembers the objects the previous `ChooseObjects` chose,
    /// replacing what it remembered (rule 607.2: its linked ability refers
    /// to "the last chosen card", `ObjectFilter::remembered_by_source`), if
    /// it's still the object it was (400.7).
    RememberChosen,
    /// Rule 607.2: this permanent remembers these objects, in place of what
    /// it remembered ("the last chosen card").
    Remember(Objects),
    /// "This Class's level becomes N" (rule 717.2a, a class level bar's
    /// activated ability): the source, if it's still the permanent it was,
    /// gets the level designation N (717.2b), firing `GameEvent::LevelBecame`.
    ClassLevelBecomes(u32),
}

/// How long permanents an `Effect::PhaseOut` phases out can't phase in
/// (rule 702.26a: until then, they don't phase in during the untap step).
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
pub enum CantPhaseIn {
    /// "Until the end of your next turn, they can't phase in" (rule
    /// 611.2a).
    UntilEndOfYourNextTurn,
    /// "It can't phase in for as long as [condition]" (rule 611.2b: if the
    /// duration never starts, they phase in as usual): "for as long as you
    /// control this Saga" is `ForAsLongAs::YouControlSource`.
    ForAsLongAs(ForAsLongAs),
}

/// An additional step a player gets (rules 500.9, 500.10a):
/// `Effect::AdditionalStep`.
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
pub struct AdditionalStep {
    pub step: crate::turn::Step,
    /// The player who gets it (only on their own turn).
    #[serde(default = "controller_ref")]
    pub player: PlayerRef,
}

fn controller_ref() -> PlayerRef {
    PlayerRef::Controller
}

/// `Effect::AdditionalStep`, or the bare step saved before it named a
/// player (the controller's).
fn additional_step_or_step<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<AdditionalStep, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StepOrStruct {
        Step(crate::turn::Step),
        Struct(AdditionalStep),
    }
    Ok(match StepOrStruct::deserialize(d)? {
        StepOrStruct::Step(step) => AdditionalStep {
            step,
            player: PlayerRef::Controller,
        },
        StepOrStruct::Struct(a) => a,
    })
}

/// A combat phase a player skips (rules 500.11, 614.10a):
/// `Effect::SkipNextCombatPhase`.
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
pub struct SkipCombatPhase {
    pub player: PlayerRef,
    /// "Their next combat phase this turn" (rule 611.2a): the effect ends
    /// with the turn, whether or not a combat phase was skipped.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub this_turn: bool,
}

/// `Effect::SkipNextCombatPhase`, or the bare player saved before it could
/// be limited to the turn.
fn skip_combat_phase_or_player<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<SkipCombatPhase, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum PlayerOrStruct {
        Player(PlayerRef),
        Struct(SkipCombatPhase),
    }
    Ok(match PlayerOrStruct::deserialize(d)? {
        PlayerOrStruct::Player(player) => SkipCombatPhase {
            player,
            this_turn: false,
        },
        PlayerOrStruct::Struct(skip) => skip,
    })
}

/// What a permanent put onto the battlefield enters attached to (rule
/// 303.4f): an object, or a player (702.5d: an Aura that enchants players).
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
pub enum EntersAttachedTo {
    Object(Objects),
    Player(PlayerRef),
}

/// `PutOntoBattlefield::counters` as saved: the list it is now, or the one
/// optional pair it was (`null` or `[kind, amount]`).
fn entry_counters<'de, D>(deserializer: D) -> Result<Vec<(CounterKind, Amount)>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Many(Vec<(CounterKind, Amount)>),
        One((CounterKind, Amount)),
    }
    Ok(match Option::<Saved>::deserialize(deserializer)? {
        None => vec![],
        Some(Saved::Many(list)) => list,
        Some(Saved::One(pair)) => vec![pair],
    })
}

/// "[A player] guesses which number you chose" (rule 608.2d;
/// `Effect::SecretlyChooseNumbers::guess`): one of the numbers it could be,
/// before it's revealed; what follows once it is. The number chosen is
/// `Amount::ChosenNumber` there, and their guess `Amount::GuessedNumber`.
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
pub struct NumberGuess {
    pub by: PlayerRef,
    pub right: Effect,
    pub wrong: Effect,
}

/// `Amount::PlayerCounters`'s player and kind, or a saved
/// `PoisonCounters`, which named the player alone (rule 122.1f: poison).
fn player_counters_or_poison<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<(PlayerRef, CounterKind), D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Kind(PlayerRef, CounterKind),
        Poison(PlayerRef),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Kind(p, k) => (p, k),
        Saved::Poison(p) => (p, CounterKind::poison()),
    })
}

/// `Effect::AttachToPlayer`: what is attached, and to which player. Whoever
/// performs the instruction chooses (rule 608.2d) among those that qualify
/// and that the Aura can enchant (303.4j); with none, it doesn't move.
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
pub struct PlayerToEnchant {
    /// The Aura.
    pub what: Objects,
    /// "To one of your opponents", relative to the effect's controller.
    pub to: crate::ability::Who,
    /// "Another one": not the player it's attached to.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub another: bool,
    /// "Chosen at random" (`state.rng`; nobody chooses).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub at_random: bool,
}

/// `Effect::AttachToPlayer`, or the objects alone it held in states saved
/// before it said which player.
fn player_to_enchant_or_objects<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<PlayerToEnchant, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Player(PlayerToEnchant),
        Objects(Objects),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Player(player) => player,
        Saved::Objects(what) => PlayerToEnchant {
            what,
            to: crate::ability::Who::Any,
            another: false,
            at_random: false,
        },
    })
}

/// `Effect::PhaseOut::cant_phase_in`, or the flag it replaced (`true` is
/// `UntilEndOfYourNextTurn`).
fn cant_phase_in_or_flag<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<CantPhaseIn>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum DurationOrFlag {
        Flag(bool),
        Duration(Option<CantPhaseIn>),
    }
    Ok(match DurationOrFlag::deserialize(d)? {
        DurationOrFlag::Flag(true) => Some(CantPhaseIn::UntilEndOfYourNextTurn),
        DurationOrFlag::Flag(false) => None,
        DurationOrFlag::Duration(d) => d,
    })
}

fn up_to_or_saved_only_one_flag<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<u32>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum CountOrFlag {
        Flag(bool),
        Count(Option<u32>),
    }
    Ok(match CountOrFlag::deserialize(d)? {
        CountOrFlag::Flag(true) => Some(1),
        CountOrFlag::Flag(false) => None,
        CountOrFlag::Count(n) => n,
    })
}

/// `true`, as a serde default (`Effect::Search::shuffle`).
/// Two piles, the usual number (a serde default; rule 700.3).
pub(crate) fn two_piles() -> u32 {
    2
}

pub(crate) fn is_two_piles(n: &u32) -> bool {
    *n == 2
}

fn yes() -> bool {
    true
}

/// Whether a flag that defaults to `true` is `true` (left out when saved).
fn is_yes(b: &bool) -> bool {
    *b
}

/// `Effect::Search`'s requirements, or the `different_names` flag they
/// replaced (`true` is `[DifferentNames]`).
fn together_or_different_names<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<crate::target::Together>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum TogetherOrFlag {
        Together(Vec<crate::target::Together>),
        Flag(bool),
    }
    Ok(match TogetherOrFlag::deserialize(d)? {
        TogetherOrFlag::Together(t) => t,
        TogetherOrFlag::Flag(true) => vec![crate::target::Together::DifferentNames],
        TogetherOrFlag::Flag(false) => vec![],
    })
}
