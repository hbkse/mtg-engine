//! The objects and players an effect is about (rules 109.5, 115.10, 608.2c).

use super::{Amount, EntersAttachedTo};
use crate::event::{EventFilter, Window};
use crate::ids::PlayerId;
use crate::name::Name;
use crate::target::ObjectFilter;
use serde::{Deserialize, Serialize};

impl PlayerRef {
    /// The serde default for fields added after data was written: "you".
    pub fn controller() -> PlayerRef {
        PlayerRef::Controller
    }

    /// An instruction to each of several players ("each player", "each
    /// opponent", "each target player", "each other player"): rule 608.2c,
    /// each of them performs their own part of it, and "that player"
    /// ("their", "they") in its numbers means the player each part is
    /// for (`Effect::LoseLife`, `Discard`, `PlayerSacrifices`: "each player
    /// loses half their life / discards half the cards in their hand").
    pub fn is_each(self) -> bool {
        matches!(
            self,
            PlayerRef::EachOpponent
                | PlayerRef::EachPlayer
                | PlayerRef::EachOtherThanThatPlayer
                | PlayerRef::EachTargetPlayer
                | PlayerRef::EachPlayerStartingWithYou
                | PlayerRef::EachOtherThanTarget(_)
                | PlayerRef::EachOtherThanTriggering
                | PlayerRef::CoinCameUpTails
                | PlayerRef::EachWhoDoes
                | PlayerRef::EachFriend
                | PlayerRef::EachFoe
        )
    }

    pub fn is_controller(&self) -> bool {
        *self == PlayerRef::Controller
    }
}

/// What a triggered ability's words call "it" or "that [object]" (rule
/// 608.2k), by its part in the event.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
#[walk(node = that)]
pub enum That {
    /// The object the event was about (`Objects::Triggering`).
    Triggering,
    /// The other one (`Objects::TriggeringOther`).
    TriggeringOther,
    /// The first of the objects an earlier instruction gave that name
    /// (`Objects::Called`): "that spell's controller".
    Called(Name),
}

/// The target at that index.
impl From<usize> for Objects {
    fn from(index: usize) -> Objects {
        Objects::Target(index)
    }
}

impl From<That> for Objects {
    fn from(that: That) -> Objects {
        match that {
            That::Triggering => Objects::Triggering,
            That::TriggeringOther => Objects::TriggeringOther,
            That::Called(name) => Objects::Called(name),
        }
    }
}

/// Which player(s) an effect refers to.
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
#[walk(node = player)]
pub enum PlayerRef {
    /// The controller of the spell or ability ("you").
    Controller,
    /// The target at this index (must be a player target).
    Target(usize),
    /// The controller of the object target at this index.
    ControllerOfTarget(usize),
    /// The owner of the object target at this index ("its owner", rule
    /// 108.3), as it is now or last existed.
    OwnerOfTarget(usize),
    /// The owner of the source ("[this card]'s owner", rule 108.3), who
    /// may not be its controller; as it is now or last existed.
    OwnerOfThis,
    EachOpponent,
    EachPlayer,
    /// A specific player (used when an effect is split per player as it
    /// resolves).
    Specific(PlayerId),
    /// The player bound by `Effect::ForEachPlayer` ("that player"); in
    /// the numbers of an instruction to each of several players
    /// (`PlayerRef::is_each`), the player each part is for (rule 608.2c).
    ThatPlayer,
    /// "Any other player" / "each other player": every player but "that
    /// player", in APNAP order (rule 101.4). (With more than two players,
    /// "any other player may pay" asks each in turn, and each one's answer
    /// counts on its own.)
    EachOtherThanThatPlayer,
    /// "Defending player" in an ability of an attacking creature (rule
    /// 508.5): the player the source is attacking (or the controller of the
    /// planeswalker it attacks), or was attacking before it left combat; for
    /// an Aura or Equipment, the one the creature it's attached to attacks.
    DefendingPlayer,
    /// "The chosen player" of a gift (rule 702.174a): the opponent the
    /// gift of the spell the source is or was was promised to.
    GiftRecipient,
    /// "Each target player" / "any number of target players each ...":
    /// every player chosen as a target (rule 115.1), in APNAP order.
    EachTargetPlayer,
    /// "Enchanted creature's controller" / "equipped creature's
    /// controller" (rules 303.4, 301.5): the controller of the permanent
    /// the source is attached to (as it last was, if the source has left
    /// the battlefield). Also in a trigger event ("at the beginning of the
    /// upkeep of enchanted creature's controller",
    /// `EventPredicate::PlayerIs`).
    ControllerOfAttached,
    /// "Its owner" of the permanent the source is attached to ("enchanted
    /// creature deals 1 damage to its owner", rule 108.3), as it last was
    /// if the source or it has left the battlefield.
    OwnerOfAttached,
    /// "Enchanted player" (rule 702.5d: an Aura that enchants a player):
    /// the player the source is attached to (as it last was, if the source
    /// has left the battlefield). Also in a trigger event ("whenever
    /// enchanted player is dealt damage", `EventPredicate::PlayerIs`).
    EnchantedPlayer,

    /// "Starting with you, each player ...": every player in turn order,
    /// the controller first (rule 101.1: the card's text sets the order
    /// that 101.4 would otherwise give, the active player first).
    EachPlayerStartingWithYou,
    /// "Choose a player. That player adds ..." in a mana ability (rules
    /// 605.1a, 605.3a, 106.4): the player its controller chose as it was
    /// activated (`AdditionalCost::ManaAbilityPlayer`), its controller when
    /// the action names none.
    ChosenForManaAbility,
    /// "The chosen player" (rules 614.12a / 607.2d): the player chosen as
    /// the source entered (`EnterChoiceKind::Player` / `Opponent`), as it
    /// is now or last existed.
    ChosenPlayer,
    /// "Its controller" of the object an amount is computed for (rule
    /// 608.2h; `Predicate::AmountForItAtLeast`, like
    /// `ControllerFilter::ItsController`), as it is or last existed: "a
    /// player who was dealt combat damage by three or more Pirates this
    /// turn" as the controller of each permanent judged. No one otherwise.
    ItsController,
    /// "That player or that permanent's controller", of an "any target" at
    /// this index: the player, or the object's controller as it is or last
    /// existed (rule 608.2h).
    TargetOrItsController(usize),
    /// "That player", in a triggered ability (rules 603.2, 608.2k): the
    /// player its event was about.
    Triggering,
    /// "Its controller", of the object a triggered ability is about: as it
    /// is now or last existed (rule 608.2h).
    ControllerOf(That),
    /// "Its owner", likewise (rule 108.3).
    OwnerOf(That),
    /// "Each other player" than the one the trigger event was about
    /// ("whenever a player casts ..., each other player ..."), in APNAP
    /// order (rule 101.4).
    EachOtherThanTriggering,
    /// "Each other player" than the player target (or riding player) at
    /// this index ("whenever a player casts ..., each other player ..."),
    /// in APNAP order (rule 101.4).
    EachOtherThanTarget(usize),
    /// "The active player" (rule 102.1: the player whose turn it is), as
    /// the effect runs.
    ActivePlayer,
    /// "The monarch" (rule 726.1), as it's asked; no one while there is none
    /// (726.5).
    Monarch,
    /// "The player who has the initiative" (rule 727.1), as it's asked; no
    /// one while there is no initiative.
    WithInitiative,
    /// "Each opponent who voted for a choice you voted for" (`for_yours`),
    /// or "... for a choice you didn't vote for" (rule 701.38), of the votes
    /// `ResolutionContext::votes` keeps.
    OpponentsVoting {
        for_yours: bool,
    },
    /// "[Granting object]'s controller" in an ability another object's
    /// effect grants ("{7}: Hold for Ransom's controller sacrifices it",
    /// rule 201.5a: the name means the granting object): that object's
    /// controller, as it is now or last existed (608.2h); on an ability
    /// that wasn't granted, the source's controller.
    ControllerOfGranter,
    /// "The player who cast [the granting spell]" in an ability that spell
    /// gives (rules 201.5a, 601.2a), whoever controls the spell as it
    /// resolves: fixed as it does; no one for a copy that wasn't cast. On
    /// an ability a permanent's static ability grants, whoever cast that
    /// permanent; on one that wasn't granted, its source.
    CasterOfGranter,
    /// "Each player whose coin comes up tails" (rule 608.2c): of the last
    /// `Effect::EachFlipsCoin` of this resolution, in APNAP order (101.4).
    CoinCameUpTails,
    /// "Each player who does": those who chose to do what the last
    /// `Effect::EachPlayerMay` of this resolution offered, in APNAP order
    /// (101.4).
    EachWhoDoes,
    /// "Each friend" (rules 608.2c-d): the players chosen as friends by the
    /// last `Effect::ChooseFriendOrFoe` of this resolution, in APNAP order
    /// (101.4).
    EachFriend,
    /// "Each foe": those chosen as foes by it, in APNAP order.
    EachFoe,
    /// "That player" of an ability that refers to the target of another
    /// ability of the same object ("When this creature enters, target player
    /// loses 6 life. When this creature leaves the battlefield, that player
    /// gains 6 life", rule 607.2): the player who last became the target of
    /// an ability of this object, whether or not that ability has resolved
    /// (`GameObject::last_targeted`); nobody if there was none.
    LastTargeted,
}

impl Objects {
    /// The serde default of fields that are "this" unless stated.
    pub fn this() -> Objects {
        Objects::This
    }
    pub fn is_this(&self) -> bool {
        *self == Objects::This
    }
    /// "Those creatures": what the instruction named `name`
    /// (`Effect::named`) moved, created, chose or dealt damage to.
    pub const fn named(name: &'static str) -> Objects {
        Objects::Called(Name::new(name))
    }
}

/// The objects an instruction refers to (rule 609.1). Filters are
/// evaluated for the controller ("you") with the source as "this".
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
#[walk(node = objects)]
pub enum Objects {
    /// The source of the spell or ability ("this creature", "this card"),
    /// tracked by object: rule 707.11, it's still the same permanent after
    /// it changes names or becomes a copy of something else.
    This,
    /// The object target at this index (rule 115.1).
    Target(usize),
    /// Every object chosen as a target, once each; `Amount::Listings` is
    /// how many times each was listed (divided effects, rule 601.2d).
    EachTarget,
    /// What the source is attached to ("enchanted creature").
    Attached,
    /// Every object matching the filter (rule 115.10: not targets).
    Matching(ObjectFilter),
    /// The cards exiled "with" the source: "the exiled card", "cards
    /// exiled with this creature". Rules 607.1 / 607.2a: this ability is
    /// linked to the source's ability that exiled them
    /// (`Effect::ExileWithSource`, `CardDestination::ExileWithSource`), and
    /// refers only to cards that ability exiled, still in exile. 607.3:
    /// "the exiled card" means each of them if there are several.
    ExiledWithThis,
    /// The objects the previous instruction moved or created, as the new
    /// objects they became (rule 400.7j). A register, for the engine and
    /// games saved before results had names, as are `LastChosen` and
    /// `Tracked`: a card writes `Objects::named`.
    LastMoved,
    /// "Each [object] with the most votes or tied for most votes" (rule
    /// 701.38); none without votes.
    MostVoted,
    /// "Each [object] with one or more votes" (rule 701.38).
    VotedFor,
    /// The permanents "put onto the battlefield with" the source, still on
    /// the battlefield (rule 607.2c: linked to the ability that put them
    /// there, `Effect::Link`); a leaves-the-battlefield ability
    /// finds them through last known information (603.10a).
    LinkedToThis,
    /// The permanent most recently sacrificed by this spell or ability (or,
    /// for a cost "reveal a card from your hand", the revealed card; for a
    /// discard cost, "the discarded card", rule 400.7j: the card in the
    /// graveyard).
    LastSacrificed,
    /// Every object that paid this spell's or ability's cost ("the
    /// sacrificed creatures", "the discarded cards"), as the objects they
    /// became (rule 400.7j); their characteristics as they last existed
    /// are `Aggregate::TotalPowerAsLastExisted` (608.2h).
    PaidForCost,
    /// "The exiled creature": what paid this spell's or ability's cost, as
    /// the permanents they were, so their characteristics are their last
    /// known information (rule 608.2h: a copy's mana value, none for a
    /// face-down creature), not the cards' they became.
    PermanentsPaidForCost,
    /// "Each creature that convoked this spell" (rule 702.51c; of a permanent,
    /// the spell it was, 400.7d), by their ids on the battlefield: one that
    /// has left it is among them, as it last existed there (608.2h).
    ConvokedThis,
    /// "Each of those [targets]" for one of several instances of the word
    /// "target" that take several each: those of the instance at this index,
    /// in the order they're written (a spec with `separate_word` starts the
    /// next). For "any number of target ..." before another target
    /// (`TargetSpec::any_number`), whose targets no index reaches.
    TargetsOfInstance(usize),
    /// The objects the previous `ChooseObjects` chose (a register).
    LastChosen,
    /// "That creature", "the exiled cards": the objects the instruction of
    /// that name (`Effect::named`) moved, created, chose or dealt damage to,
    /// as the objects they became (rules 608.2c, 400.7j); none if it wasn't
    /// followed.
    Called(Name),
    /// Rules 608.2c / 400.7: the objects `Effect::TrackObjects` last named
    /// in this resolution ("the exiled card", "the other"), those that are
    /// still the same objects (one that changed zones since isn't).
    Tracked,
    /// "Each [permanent] tapped this way" (rule 701.26a): the permanents the
    /// last `Effect::Tap` of this resolution tapped.
    LastTapped,
    /// "The last red instant or sorcery spell that dealt damage to you"
    /// (`EventFilter::latest`), "the sorcery spells cast this turn" (rules
    /// 700.1, 608.2h): the objects with that role in the window's events
    /// matching `event`, whether or not they still exist, the earliest
    /// first. Give them a name to act on them (`Effect::call`,
    /// `Effect::ChooseOneOf`).
    InEvents {
        event: Box<EventFilter>,
        window: Window,
        role: crate::target::EventRole,
    },
    /// "[All other] spells and abilities" on the stack (rules 113.3b-c,
    /// 113.7): each spell matching `spells` (none when `None`) and each
    /// activated and triggered ability `abilities` control(s) (none when
    /// `None`), relative to the controller, the topmost first; never the
    /// spell or ability resolving. With `Effect::ForEachObject` and
    /// `Objects::Affected`: "copy all other activated and triggered abilities
    /// you control", "choose new targets for any number of other spells
    /// and/or abilities" (115.7d: keeping one's targets is choosing them).
    OnStack {
        spells: Option<ObjectFilter>,
        abilities: Option<crate::ability::Who>,
    },
    /// The top `count` cards of each referenced player's library.
    TopOfLibrary { of: PlayerRef, count: Box<Amount> },
    /// The bottom `count` cards of each referenced player's library (rule
    /// 401.1: a library is an ordered pile; "exile that many cards from the
    /// bottom of your library"), the bottommost first.
    BottomOfLibrary { of: PlayerRef, count: Box<Amount> },
    /// Rule 120.1: the object dealing the damage of the `Effect::DealDamage`
    /// being followed, when several each deal damage ("equal to their
    /// power": each one's own).
    DamageSource,

    /// "Its" in a static ability's amount, for each object the ability
    /// affects ("each non-Human creature you control gets +1/+1 for each
    /// of its creature types"): the object the effect is being applied to,
    /// the amount computed for each as the layers apply it (rules 611.3a,
    /// 613.4c); in `Effect::Pump`'s amounts, each creature it pumps, its
    /// amounts computed for it as the effect begins ("double the power and
    /// toughness of each creature you control", 701.10b, 608.2h); in a
    /// damage effect's amount, each object it's dealt to ("2 damage to each
    /// creature for each Aura attached to that creature"), outside
    /// `Effect::ForEachObject`; nothing anywhere else.
    Affected,
    /// "The returned creature": the permanent returned to its owner's hand
    /// to pay the cost of the spell the source is or was (web-slinging
    /// 702.188a, sneak 702.190a), by its id on the battlefield, so its
    /// characteristics are its last known information (608.2h).
    ReturnedForCost,
    /// "The discarded card": the cards discarded to pay the costs of the
    /// spell the source is or was ("Kicker—{2}{B}, Discard a creature card",
    /// rule 400.7j), also as it enters the battlefield and from there on
    /// (400.7d); of a copy, those discarded for the original (707.10).
    DiscardedForCost,
    /// "The sacrificed creature": the permanents sacrificed to pay the costs
    /// of the spell the source is or was (emerge 702.119a, an additional
    /// cost), also as it enters the battlefield and from there on (400.7d),
    /// by their ids on the battlefield, so their characteristics are their
    /// last known information (608.2h); of a copy, those sacrificed for the
    /// original (707.10). (An activated ability's own cost is
    /// `PermanentsPaidForCost`.)
    SacrificedForCost,
    /// "The chosen [creature or card]": the object chosen for the cost of
    /// the spell the source is or was ("as an additional cost to cast this
    /// spell, choose ...", rules 601.2b, 118.8; or beheld for it, "the
    /// creature you chose or the card you revealed", 701.4a), by its id then, so its
    /// characteristics are as it is or last existed (608.2h).
    ChosenForCost,
    /// "Those exiled cards": the cards exiled to pay the cost of this spell
    /// or ability (`Cost::ExileAnyNumber`), still in exile (rule 400.7:
    /// the new objects there).
    ExiledForCost,
    /// "That spell": the spells this resolving spell or ability let a
    /// player cast while it resolves (`Effect::CastIfAble`,
    /// `Effect::CastAnyNumber`, ...), as the spells the cards became (rule
    /// 400.7h), while they're still spells.
    CastThisWay,
    /// "That permanent" after "if an ability of a [permanent] is countered
    /// this way": the sources of the abilities this spell or ability
    /// countered (rules 701.6a, 113.7a: the object an ability came from),
    /// those still the same permanents on the battlefield (400.7).
    CounteredAbilitySources,
    /// "That creature", for a token created as a copy of it ("for each
    /// creature attacking you, create a token that's a copy of that creature
    /// and that's blocking that creature"): what each of these tokens, which
    /// an `Effect::CreateTokenCopies` of this resolution created, was
    /// created as a copy of (rule 707.2). A token a replacement effect
    /// created as well or instead counts with those it's created with.
    CopiedBy(Box<Objects>),
    /// "That artifact or creature" a spell targets: the objects the spell
    /// or ability at this target index targets (rule 115.1); for the one
    /// that triggered this ability, those it targeted as the ability
    /// triggered (603.10a, 115.7), as they last existed if they have left
    /// their zone since (608.2h: a copy of one is made from its last known
    /// information).
    TargetsOf(#[serde(deserialize_with = "boxed_object_or_saved_target")] Box<Objects>),
    /// Rule 608.2b: the object chosen for the target at this index, even
    /// if it has become an illegal target, for a part of the effect that
    /// only names which object it is, neither affecting it nor reading its
    /// information ("another target creature blocks it this turn if
    /// able": the second creature must block the first even when the first
    /// became illegal). `Target(i)` is the reference that acts on it or
    /// reads it, and denotes nothing once it's illegal. Once the object
    /// has left its zone it's a new object (400.7): this denotes nothing.
    TargetAsChosen(usize),
    /// Rule 608.2k: the object a triggered ability triggered on ("whenever
    /// enchanted creature attacks, ... it"), never one of its numbered
    /// targets. In a delayed or reflexive trigger whose own event is about
    /// no object, the one the ability that created it triggered on. In a
    /// replacement effect, or what follows a prevention or regeneration,
    /// the object of the event it applied to. Nothing anywhere else.
    Triggering,
    /// "The other object" a trigger event was about (rule 608.2k): what
    /// became the target, the permanent dealt damage by "this creature" or
    /// the source that dealt it to one, the attached Aura, the exploited
    /// creature (`GameEvent::related`).
    TriggeringOther,
}

/// Reads which spell or ability an instruction is about, or the target
/// index it was saved as.
pub(crate) fn object_or_saved_target<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Objects, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Target(usize),
        Object(Objects),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Target(i) => Objects::Target(i),
        Saved::Object(what) => what,
    })
}

/// `object_or_saved_target` for `Objects::TargetsOf`.
fn boxed_object_or_saved_target<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Box<Objects>, D::Error> {
    object_or_saved_target(d).map(Box::new)
}

/// Reads a saved `Effect::Sacrifice`: today's `{ what, player }` (a missing
/// `player` is "you"), or the form before it, the bare `Objects`, read as
/// "you sacrifice them" (rule 701.21a).
pub(super) fn saved_sacrifice<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<(Objects, Option<PlayerRef>), D::Error> {
    fn you() -> Option<PlayerRef> {
        Some(PlayerRef::Controller)
    }
    #[derive(Deserialize)]
    struct Now {
        what: Objects,
        #[serde(default = "you")]
        player: Option<PlayerRef>,
    }
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Now(Now),
        Before(Objects),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Now(n) => (n.what, n.player),
        Saved::Before(what) => (what, you()),
    })
}

/// Reads a saved `ManaProduce::CouldProduce`: the objects it is about, or
/// the filter alone.
pub(super) fn objects_or_filter<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Objects, D::Error> {
    #[allow(clippy::large_enum_variant)]
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Now(Objects),
        Before(ObjectFilter),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Now(of) => of,
        Saved::Before(filter) => Objects::Matching(filter),
    })
}

/// `Effect::CopySpell::spells`, or the target index it replaced.
pub(super) fn objects_or_target_index<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Objects, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum ObjectsOrIndex {
        Index(usize),
        Objects(Objects),
    }
    Ok(match ObjectsOrIndex::deserialize(d)? {
        ObjectsOrIndex::Index(i) => Objects::Target(i),
        ObjectsOrIndex::Objects(o) => o,
    })
}

/// `Effect::CreateTokens::attached_to`, or the objects alone it was saved as
/// before it could be a player.
pub(super) fn attached_to_or_objects<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<EntersAttachedTo>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        To(EntersAttachedTo),
        Objects(Objects),
    }
    Ok(Option::<Saved>::deserialize(d)?.map(|saved| match saved {
        Saved::To(to) => to,
        Saved::Objects(o) => EntersAttachedTo::Object(o),
    }))
}

pub(super) fn one_card() -> u32 {
    1
}

pub(super) fn is_one_card(n: &u32) -> bool {
    *n == 1
}
