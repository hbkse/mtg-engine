//! Targets (rule 115) and the object filters that describe what a spell or
//! ability can target or affect ("creature you control", "noncreature
//! spell", "creature without flying", ...).
//!
//! Rules embodied here: 115.1 / 115.1a / 115.1c / 115.1d: spells, activated and
//! triggered abilities are targeted when they say "target" (`TargetSpec`,
//! one per instance of the word); 115.2: only permanents are legal targets
//! unless the text says otherwise (spells on the stack, cards in graveyards,
//! players: `FilterZone`, `TargetFilter::Player`); 115.4: "any target";
//! 115.6 / 601.2c: "up to N" targets may be left unchosen (`optional`);
//! 109.2: a description with a card type means a permanent of that type
//! (`ObjectFilter` defaults to the battlefield; 609.2: effects apply only
//! to permanents unless they say otherwise), 109.2a a "card" in a zone,
//! 109.2b a "spell" on the stack.

use crate::ability::Keyword;
use crate::card::{CardType, Supertype};
use crate::effect::Objects;
use crate::effect::{Amount, Quantity};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::Color;
use crate::object::CounterKind;
use serde::{Deserialize, Serialize};
use std::ops::Not;

/// Restricts by who controls an object (or owns it, for cards in
/// graveyards), relative to the controller of the spell or ability.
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
#[walk(node = whose)]
pub enum ControllerFilter {
    Any,
    You,
    Opponent,
    /// A specific player (resolved from "target player" as an effect runs).
    Specific(PlayerId),
    /// The player target at this index of the resolving spell or ability.
    TargetPlayer(usize),
    /// "That player or that planeswalker's controller" (rule 115.1): the
    /// player target at this index, or the controller of the object
    /// target there (as it is now or last existed).
    TargetPlayerOrController(usize),
    /// The controller of that object (rule 608.2h: as it is now or last
    /// existed): "[something] its controller controls".
    ControllerOf(crate::effect::That),
    /// The player a triggered ability triggered on ("that player controls"),
    /// resolved as the trigger is put on the stack.
    TriggeringPlayer,
    /// A player the ability's source dealt combat damage to this turn.
    DealtCombatDamageBySource,
    /// The player bound by `Effect::ForEachPlayer` ("that player"),
    /// resolved as the effect runs.
    ThatPlayer,
    /// "Enchanted player" (rule 702.5d): the player the source Aura is
    /// attached to.
    EnchantedPlayer,
    /// "Other than that player" (rules 115.1, 702.5d): any player but the
    /// one the source Aura is attached to ("any number of target players
    /// other than that player").
    OtherThanEnchantedPlayer,
    /// "Defending player" (rule 508.5): the player the source is attacking
    /// (the controller of the planeswalker it's attacking), or was before
    /// it left combat; for an Aura or Equipment, the one the creature it's
    /// attached to is attacking ("whenever enchanted creature attacks, ...
    /// defending player's graveyard").
    DefendingPlayer,
    /// "The monarch" (rule 726.1; no one while there is none, 726.5): "creatures
    /// the monarch controls", "attacking the monarch".
    Monarch,
    /// "The player with the most life or tied for most life" (rules 119.1,
    /// 702.105a): any player no other has more life than.
    MostLife,
    /// The active player (rule 102.1: the player whose turn it is): "during
    /// their turn" for what a player does ("the first spell each player
    /// casts during each of their turns").
    ActivePlayer,
    /// "Its controller" for an Aura or Equipment (rules 303.4, 301.5): the
    /// controller of the permanent the source is attached to, as it is or
    /// last existed (608.2h): "the number of cards in its controller's
    /// graveyard" on "enchanted creature gets ...".
    ControllerOfAttached,
    /// "The chosen player" of the source (rules 614.12a / 607.2d:
    /// `EnterChoiceKind::Player` / `Opponent`).
    ChosenPlayer,
    /// "Players who chose [word]" (rules 614.12a / 607.2d:
    /// `EnterChoiceKind::WordOfEachPlayer`) as the source entered: 0 for the
    /// first word, 1 for the second.
    ChoseWord(usize),
    /// "Its controller" for the object an amount is computed about
    /// (`Objects::Affected`): the object a filter is judging when its bound
    /// is computed for it ("target creature with mana value less than or
    /// equal to the number of cards in its controller's graveyard", rules
    /// 115.1, 202.3, 608.2h), or the object a static ability's effect
    /// applies to; as it is or last existed.
    ItsController,
}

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
pub enum FilterZone {
    Battlefield,
    Stack,
    Graveyard,
    Library,
    Hand,
    Exile,
    /// The command zone (rule 408), public to all: "a commander you own from
    /// the command zone".
    Command,
    /// Any zone ("a source you control": rule 109.2c, a source in any
    /// zone).
    Any,
    /// Outside the game (rule 400.11: not a zone): "a card you own from
    /// outside the game" (400.11b), a card of the owner's sideboard.
    Outside,
}

impl FilterZone {
    /// `Graveyard` (a serde default).
    pub fn graveyard() -> FilterZone {
        FilterZone::Graveyard
    }
    /// `Library` (a serde default).
    pub fn library() -> FilterZone {
        FilterZone::Library
    }
}

/// A description of game objects ("creature you control", "nonland card
/// in your graveyard", "spell that targets this creature"): a zone and a
/// list of predicates, all of which must hold. An empty list matches every
/// object in the zone. Build filters with the builders below
/// (`ObjectFilter::creature().you_control().nontoken()` style); a new
/// concept is one `Predicate` arm here plus one arm in
/// `engine::targets::eval`.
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
#[walk(node = filter)]
pub struct ObjectFilter {
    pub zone: FilterZone,
    /// Every one of these must hold.
    #[serde(default, deserialize_with = "saved_predicates")]
    pub all: Vec<Predicate>,
}

/// One condition on an object. Rule 608.2j: a filter checks only the
/// characteristics it names. "Non-X" is `Not(X)`; "X or Y" is a list
/// predicate (`Type`, `Color`, ...: at least one of) or `AnyOf` whole
/// filters.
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
#[walk(node = predicate)]
pub enum Predicate {
    // ----- Logic
    /// The inner predicate doesn't hold ("nonland", "nontoken", "that
    /// aren't [something]", "another").
    Not(#[serde(deserialize_with = "saved_boxed_predicate")] Box<Predicate>),
    /// The object matches at least one of these filters (each with its own
    /// zone): "artifact, enchantment, or creature with flying".
    AnyOf(Vec<ObjectFilter>),

    // ----- Characteristics (rule 109.3); also checked for cards outside
    // the game and for objects as they last existed
    /// Has at least one of these card types.
    Type(Vec<CardType>),
    /// Has at least one of these card types in its copiable values (rule
    /// 707.2: its card with copy effects applied), ignoring type-changing
    /// effects: sunburst's "if this object is entering as a creature,
    /// ignoring any type-changing effects that would affect it" (702.44a).
    /// A card outside the game, or an object as it last existed, is judged
    /// by its card.
    CopiableType(Vec<CardType>),
    /// The card it is matches this ("an artifact or creature card from
    /// among those cards", of cards that may have become permanents or
    /// spells since): judged by the characteristics the card has anywhere
    /// but the battlefield and the stack, front face up, whatever it's a
    /// copy of, transformed into or cast as (rules 400.7, 707.2, 712.8a;
    /// `GameState::card_it_is`). A token and a copy of a spell aren't cards
    /// (108.2b).
    CardItIs(Box<ObjectFilter>),
    /// Is at least one of these colors. Rule 608.2j: only the named color
    /// is checked, so a white-and-black creature is black (and `Not` of it
    /// is "nonblack").
    Color(Vec<Color>),
    /// Rule 105.2b: two or more colors ("multicolored").
    Multicolored,
    /// Rules 105.2 / 105.5: the number of its colors within `min..=max`
    /// (either bound optional): "exactly two colors" (a color pair).
    ColorCount {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<u32>,
    },
    /// Rules 105.2 / 608.2h: the number of its colors within bounds
    /// computed as the check is made ("a creature card that's exactly that
    /// many colors plus one", that many counted from an object as it last
    /// existed).
    ColorCountAmount {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min: Option<Box<Amount>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<Box<Amount>>,
    },
    /// Rule 712.1: a double-faced card (transforming or modal, 712.2-3),
    /// or a permanent or spell represented by one (a double-faced token
    /// too, 111.10i, 707.8a).
    DoubleFaced,
    /// Rule 700.2: a modal spell (its text has modes to choose from:
    /// "choose one —", spree 702.172a, tiered 702.183a, pawprints 700.2i).
    Modal,
    /// Has at least one of these subtypes. Rule 205.3m: an object that is
    /// every creature type (a changeling, 702.73a, or by an effect) has each
    /// creature type (and so is never "non-[creature type]").
    Subtype(Vec<String>),
    /// Has at least one of these supertypes ("basic land").
    Supertype(Vec<Supertype>),
    /// Has this keyword ability ("with flying").
    Keyword(Keyword),
    /// Rule 702.164b: has toxic ("with toxic", "has toxic"): a total toxic
    /// value of 1 or more, granted toxic abilities included.
    Toxic,
    /// Rules 201.2a / 201.5: has this name now (a nameless object has none).
    Name(String),
    /// Rule 201.2a: has the name of a nonlegendary creature card. What "with
    /// the same name as [it]" is fixed as, with `Name`, for an object that has
    /// all of those names (`CharacteristicChanges::
    /// all_nonlegendary_creature_names`).
    NonlegendaryCreatureName,
    /// Mana value within `min..=max` (either bound optional).
    ManaValue {
        min: Option<u32>,
        max: Option<u32>,
    },
    /// Mana value within bounds computed as the check is made (rule
    /// 608.2h), for the filter's "you" and source ("with mana value X or
    /// less").
    ManaValueAmount {
        min: Option<Box<Amount>>,
        max: Option<Box<Amount>>,
    },
    /// Rule 202.3: mana value even (0) or odd (1).
    ManaValueParity(u32),
    /// Rule 201.2c: a different name than each object matching this
    /// filter (a nameless object has no different name).
    DifferentNameFrom(Box<ObjectFilter>),
    /// Rule 107.3: "with {X} in its mana cost": its mana cost has an X
    /// symbol.
    XInManaCost,
    /// "With mana cost {0} or {1}" (rule 202.1): its mana cost is exactly
    /// one of these, symbol for symbol. A card without a mana cost (202.1b)
    /// has none of them.
    ManaCost(Vec<crate::mana::ManaCost>),
    /// "Whose mana cost could be paid by some amount of, or all of, the mana
    /// you spent on {X}" (rules 107.3g, 601.2h): of the resolving ability's
    /// activation cost, by amount and types.
    ManaCostPayableByManaSpentOnX,
    /// Rule 107.4f: "with {H} in its mana cost" / "with a Phyrexian mana
    /// symbol in its mana cost": a Phyrexian symbol of any color, hybrid
    /// Phyrexian symbols included.
    PhyrexianManaInCost,
    /// Rule 716.2a: it "has an Adventure": it has an Adventure's
    /// alternative characteristics, whether it uses them now (a spell cast
    /// as its Adventure) or not (an adventurer card in any zone, a creature
    /// spell cast normally). An Omen (721) isn't an Adventure.
    HasAdventure,
    /// "[An Aura] with enchant [quality]" (rule 702.5a): its enchant ability
    /// is exactly this one.
    WithEnchant(Box<ObjectFilter>),
    /// "With no abilities" (rule 113.1): its current characteristics have
    /// none, so a permanent's granted abilities count (113.12: an effect
    /// that only sets a characteristic, "it's red", grants none); a card in
    /// another zone has its printed ones.
    NoAbilities,
    /// "With one or more [color] mana symbols in its mana cost" (rules
    /// 107.4, 202.1; a hybrid or Phyrexian symbol of that color counts,
    /// 107.4e-f).
    ManaSymbolOf(Color),

    // ----- Controller and status
    /// Controller for permanents and spells, owner for cards in
    /// graveyards.
    Controller(ControllerFilter),
    /// Rule 108.3: owned by a player matching this (relative to the
    /// filter's "you"): "your graveyard" for a card that left it, "a spell
    /// you don't own".
    Owner(ControllerFilter),
    /// A token.
    Token,
    /// Rule 701.27h: a transformed permanent: a transforming double-faced
    /// permanent on the battlefield with its back face up (never a modal
    /// double-faced one, 712.3).
    Transformed,
    /// Rule 108.2: a card, or an object represented by one ("creature
    /// cards you own that aren't on the battlefield", a spell cast from a
    /// card among them): not a token (111.1) and not a copy of a spell
    /// (707.10: it has no card associated with it).
    Card,
    /// Rule 114.1: an emblem (an object in the command zone that isn't a
    /// card; 114.4: its abilities function there).
    Emblem,
    Tapped,
    /// "With a [kind] counter on it".
    Counter(CounterKind),
    /// Rule 122.1: "with N or more [kind] counters on it" (`Counter` is the
    /// case of one): at least `min` counters of that kind on the object.
    CountersAtLeast {
        kind: CounterKind,
        min: u32,
    },
    /// Rule 122.1: "with one or more counters on it", of any kind.
    AnyCounter,
    /// Current power within `min..=max` (either bound optional).
    Power {
        min: Option<i32>,
        max: Option<i32>,
    },
    /// Current toughness within `min..=max` (either bound optional).
    Toughness {
        min: Option<i32>,
        max: Option<i32>,
    },
    /// "With base power and toughness [`power`]/[`toughness`]" (rule
    /// 208.4b): a creature on the battlefield with exactly those, whatever
    /// counters and effects that only modify them make of it.
    BasePowerToughness {
        power: i32,
        toughness: i32,
    },
    /// Power within bounds computed as the check is made (rule 608.2h), for
    /// the filter's "you" and source ("with greater power" than this: at
    /// least this creature's power plus one).
    PowerAmount {
        min: Option<Box<Amount>>,
        max: Option<Box<Amount>>,
    },
    /// Toughness within bounds computed as the check is made ("with
    /// toughness X or less", rule 608.2h).
    ToughnessAmount {
        min: Option<Box<Amount>>,
        max: Option<Box<Amount>>,
    },
    /// Its power plus its toughness ("total power and toughness 5 or
    /// less", rule 208.1) within bounds computed as the check is made ("a
    /// creature card with the same total power and toughness" as the
    /// creature that entered, 608.2h).
    PowerPlusToughness {
        min: Option<Box<Amount>>,
        max: Option<Box<Amount>>,
    },
    /// Rule 208.1: a creature with the greatest power among creatures its
    /// controller controls (ties included); as it last existed, compared
    /// with the creatures that player controls now.
    GreatestPowerAmongItsControllers,
    /// Shares a card type / creature type / color with at least one object
    /// matching `with` (rules 205.2a, 205.3m, 105.1): "that don't share a
    /// creature type with the chosen creature", "hexproof from each of its
    /// colors" (sources sharing a color with this).
    Shares {
        quality: SharedQuality,
        with: Box<ObjectFilter>,
        /// Only with those its own controller controls ("that don't share
        /// a creature type with the chosen creature they control": each
        /// player's creatures against that player's chosen one).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        same_controller: bool,
        /// With each of them, not just one ("shares a creature type with
        /// each creature tapped this way"); with none, nothing matches.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        with_each: bool,
    },
    /// Shares a quality with one of the objects of the events matching
    /// `event` in `window`, each as the event recorded it (rules 201.2,
    /// 205.2a, 205.3m, 105.1): "if it has the same name as a spell that
    /// was cast this turn" (a spell as it was cast, though it has left the
    /// stack, 601.2i).
    SharesWithEvents {
        quality: SharedQuality,
        event: Box<crate::event::EventFilter>,
        #[serde(
            default = "crate::event::Window::this_turn",
            skip_serializing_if = "crate::event::Window::is_this_turn"
        )]
        window: crate::event::Window,
    },
    /// Rule 208.4b: power greater than its base power, as it is now or last
    /// existed on the battlefield.
    PowerAboveBase,
    /// Rule 208.1: a creature whose power and toughness are equal (`Not`:
    /// "whose power and toughness aren't equal"); an object without them
    /// is neither.
    PowerEqualsToughness,
    /// Rule 302.6: its controller has controlled it continuously since
    /// their most recent turn began (`Not`: "came under your control this
    /// turn"); for the active player's permanents, since the turn began.
    ControlledSinceTurnBegan,
    /// Rules 301.5 / 303.4: attached to an object matching this ("each
    /// Aura attached to [that creature]", "Equipment attached to it").
    AttachedTo(Box<ObjectFilter>),
    /// Rule 702.5d: an Aura attached to a player this describes ("Curses
    /// attached to that player": `ControllerFilter::EnchantedPlayer` for the
    /// player the source enchants).
    AttachedToPlayer(ControllerFilter),
    /// Rule 603.10a: an Aura or Equipment that was attached to an object
    /// matching this as that object last existed on the battlefield, and
    /// is still the same object (400.7): "all Equipment attached to that
    /// creature" once the creature has died; or the card in a graveyard an
    /// Aura became then or as the state-based action put it there (400.7f):
    /// "Aura cards that were attached to it". Nothing while that object is
    /// on the battlefield (`AttachedTo` is what's attached now).
    WasAttachedTo(Box<ObjectFilter>),
    /// Rules 301.5 / 303.4: an object matching this is attached to it
    /// ("enchanted": an Aura; "the creature [enchanted Equipment] is
    /// attached to"; `Not`: "that isn't enchanted").
    HasAttached(Box<ObjectFilter>),
    /// Rule 702.95b: paired (by soulbond) with a creature matching this
    /// ("paired with [this creature]", "paired with a creature with
    /// soulbond"; `Not`: "unpaired"). `mechanics::soulbond`.
    PairedWith(Box<ObjectFilter>),
    /// Rule 406.3: a face-down card (in exile, 406.3a; `Not`: "face-up
    /// exiled cards"), or a face-down permanent or spell (708.2).
    FaceDown,
    /// Rule 406.3a: has at least one of these card types as the card is
    /// face up. A card exiled face down has no characteristics, but an
    /// effect letting a player play it turns it face up just before it's
    /// played, so the effect can tell a land (played) from a spell (cast):
    /// "you may play the exiled card" (hideaway, 702.75a). Rule 708.12:
    /// for a face-down permanent, its card's types ("reveal target
    /// face-down permanent. If it's a creature card"). For any other
    /// object the same as `Type`.
    TypeFaceUp(Vec<crate::card::CardType>),
    /// Rules 605.1a-b: has a mana ability, activated or triggered ("lands
    /// with mana abilities").
    HasManaAbility,
    /// Rules 602.1 / 605.1a: has at least `at_least` activated abilities
    /// (keyword abilities that are activated ones, such as equip, cycling
    /// or craft, included: `mechanics::activated_form`; a card in another
    /// zone has its printed ones, 113.3b),
    /// mana abilities counted only with `mana_abilities`: "creature cards
    /// with activated abilities that aren't mana abilities" (1, false);
    /// "this creature has another activated ability" (2, true, the ability
    /// itself counted). With `tap_cost`, only abilities with the tap
    /// symbol {T} in their cost count (rule 107.5: "an activated ability
    /// with {T} in its cost"; "tap an untapped creature you control" isn't
    /// the symbol).
    ActivatedAbilities {
        at_least: u32,
        mana_abilities: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tap_cost: bool,
    },
    /// Rule 202.3: no object matching `among` that its controller controls
    /// has a greater mana value ("the creature ... with the greatest mana
    /// value", ties included); as it last existed, against those there now.
    GreatestManaValueAmong(Box<ObjectFilter>),
    /// "With the same mana value as [an object matching this]" (rule 202.3):
    /// "protection from each mana value among artifacts you control".
    SameManaValueAs(Box<ObjectFilter>),
    /// "Whose controller controls a [filter] permanent" (rule 110.2: its
    /// controller; for a permanent that left, the one it last had): a
    /// permanent matching the filter (judged for the filter's "you" and
    /// source) is controlled by this object's controller.
    ControllerControls(Box<ObjectFilter>),
    /// The bottom card of its owner's library (rule 401.1: "all but the
    /// bottom card", `Not`).
    BottomOfLibrary,
    /// Toughness greater than its power (current values).
    ToughnessAbovePower,
    /// Rule 723.3a: a permanent that is prepared; for a spell, a prepare
    /// spell (723.3d).
    Prepared,
    /// Rule 701.60b: a suspected permanent.
    Suspected,
    /// Rule 702.158b: a permanent in this sector.
    InSector(crate::mechanics::sector::Sector),
    /// Rule 701.15b: a permanent goaded by a player `Who` describes ("goaded"
    /// is by any), as it last existed too.
    Goaded(crate::ability::Who),
    /// Rule 701.64b: a harnessed permanent.
    Harnessed,
    /// Rule 702.112b: a renowned permanent.
    Renowned,
    /// Rule 701.37b: a monstrous permanent.
    Monstrous,
    /// Rules 701.54b, 701.54e: a permanent that is a player's Ring-bearer
    /// (its controller's: the designation ends as another player gains
    /// control of it, 701.54a).
    RingBearer,
    /// Rule 702.104b: a permanent whose tribute was paid as it entered.
    TributePaid,
    /// Rule 720.3b: a solved permanent (a solved Case).
    Solved,
    /// Rule 702.171b: a saddled permanent.
    Saddled,
    /// Rule 700.9: a modified permanent: it has a counter on it, is
    /// equipped, or is enchanted by an Aura its controller controls.
    Modified,
    /// Rule 301.5a: an "equipped creature": an Equipment is attached to it
    /// (known only of a permanent now).
    Equipped,
    /// Rule 701.3a: an Aura, Equipment or Fortification attached to a
    /// permanent ("target Aura that's attached to a permanent").
    AttachedToPermanent,
    /// Rule 601.2i: the object was cast, by whoever (`CastBy` says who), not
    /// put onto the battlefield some other way.
    WasCast,
    /// Rule 702.33d: a kicked spell ("a kicked spell", "if it was kicked"):
    /// one or more of its kicker costs were paid, judged as it's being cast
    /// once its costs are announced (601.2b, for a mana restriction checked
    /// at 601.2h), on the stack, or of the permanent it became (400.7d).
    Kicked,
    /// Rule 702.194b: a spell cast using teamwork ("whenever you cast a
    /// spell using teamwork"), judged like `Kicked`.
    CastUsingTeamwork,
    /// Rules 601.2h / 702.132a: a player other than its caster spent mana to
    /// cast the spell ("if another player spent mana to cast it").
    AnotherPlayerSpentMana,
    /// Rule 601.2a: a spell its caster cast from their own hand ("spells
    /// you cast from your hand"), or the permanent it became; from another
    /// player's hand is from elsewhere (`CastFrom(FilterZone::Hand)`: from
    /// any hand, its owner's).
    CastFromHand,
    /// Rule 601.2a: a spell cast from a zone ("spells you cast from exile",
    /// "if it was cast from your graveyard"), or the permanent it became.
    /// A card in another zone (being cast, for a cost reduction or a
    /// permission) is judged by the zone it's in.
    CastFrom(FilterZone),
    /// Rule 603.6a: a permanent that entered the battlefield from this zone
    /// ("creatures that would enter from exile", judged as they'd enter,
    /// 614.12).
    EnteredFrom(FilterZone),
    /// Rules 601.1a / 305.1: a permanent this player played: a spell they
    /// cast, or a land they played ("creatures played by your opponents").
    PlayedBy(ControllerFilter),
    /// Rule 601.2a: a spell cast by this player ("if you cast it"), or the
    /// permanent it became (400.7d), whoever controls it now. An object
    /// that wasn't cast matches no player.
    CastBy(ControllerFilter),
    /// Rule 118.9: a spell cast paying this alternative cost ("cast for
    /// its warp cost"), or the permanent it became.
    AlternativeCostPaid(crate::action::AlternativeCost),
    /// Rule 702.185b: a warped card in exile.
    Warped,
    /// Rule 702.1: has this keyword ability ("a card with warp", "with
    /// disguise", "a card with flashback", "if it has unearth"), its own or
    /// one an effect gives it (613.1f).
    WithKeywordAbility(crate::ability::KeywordAbility),
    /// Rule 122.1b: has the keyword a counter of this name would give it
    /// ("flying", "hexproof from white"). A variant of hexproof isn't
    /// hexproof itself here: one that has it "from white" and "from black"
    /// has what two kinds of counter give.
    HasWhatCounterGives(String),
    /// Rules 702.16a / 702.16h: has protection from this color, alone or
    /// with others ("protection from black and from red", "from each
    /// color"). Not protection from everything, nor from a quality that
    /// isn't a color.
    ProtectionFromColor(crate::mana::Color),
    /// Rules 201.2a / 708.2a: has no name ("that don't have a name"): a
    /// face-down permanent or spell, a token or copy with no name.
    Nameless,
    /// Rule 702.143c: a foretold card in exile.
    Foretold,
    /// Rule 702.143c: a spell that was a foretold card before it was cast
    /// ("if this spell was foretold"), or the permanent it became.
    WasForetold,
    /// Entered its current zone this turn ("put there this turn").
    EnteredZoneThisTurn,
    /// A card in exile put there by an ability "you" controlled (rule
    /// 109.5), whoever controls that ability's source now.
    ExiledByYourAbility,
    /// The top card of its owner's library.
    TopOfLibrary,
    /// Was untapped as the turn began ("if it started the turn untapped").
    UntappedAtTurnStart,
    /// Rule 120.10: was dealt excess damage this turn.
    ExcessDamageThisTurn,
    /// Rules 700.1 / 603.10: between `min` and `max` events matching the
    /// pattern happened this turn with this object (as the object it is,
    /// rule 400.7, or was on the battlefield) as the event's `role`: "that
    /// dealt damage this turn", "put there from the battlefield this turn",
    /// "that you've put a +1/+1 counter on this turn", "the first time it
    /// has become tapped this turn". The pattern's other predicates are
    /// judged for the filter's "you" and "this". `window` is the events
    /// looked at, this turn's unless it says otherwise: with
    /// `Window::ThisResolution` (rule 608.2c), the objects the resolving
    /// spell or ability did it to "this way" ("if you put +1/+1 counters on
    /// five Dragons this way"), bound as the effect runs (none outside a
    /// resolution).
    EventsThisTurn {
        event: Box<crate::event::EventFilter>,
        role: EventRole,
        min: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<u32>,
        #[serde(
            default = "crate::event::Window::this_turn",
            skip_serializing_if = "crate::event::Window::is_this_turn"
        )]
        window: crate::event::Window,
    },

    // ----- Combat
    Attacking,
    /// Rule 506.5: attacking while no other creature is ("attacking alone").
    AttackingAlone,
    /// "Blocking alone": blocking while no other creature is (rule 506.5).
    /// One that left the battlefield is judged as it was then (603.10a), as
    /// for `AttackingAlone`.
    BlockingAlone,
    /// Attacking or blocking.
    InCombat,
    /// Rule 509.1h: an attacking creature that was blocked.
    Blocked,
    /// Rule 509.1g: blocking a creature matching the filter, as that
    /// creature is now or last existed ("a creature that's blocking it"),
    /// and not one removed from combat (506.4). With just "a creature" as
    /// the filter it's "a blocking creature", which it stays when what it
    /// blocks leaves combat.
    Blocking(Box<ObjectFilter>),
    /// Rule 702.22c: attacking in the same band as a creature matching the
    /// filter (itself not counted), that one as it is now or, once it has
    /// left the battlefield, as it last existed ("creatures banded with this
    /// creature").
    BandedWith(Box<ObjectFilter>),
    /// Rules 509.1g / 506.4: an attacking creature that a creature matching
    /// the filter is blocking ("each creature blocked by target creature"),
    /// neither having been removed from combat; a blocker that left the
    /// battlefield is judged as it last existed.
    BeingBlockedBy(Box<ObjectFilter>),
    /// Rules 509.1h / 506.4: an attacking creature a creature matching the
    /// filter blocked this combat, judged by this combat's blocks with that
    /// creature as it is now or last existed ("creatures that were blocked
    /// by that creature this combat", after it has left the battlefield).
    BlockedBy(Box<ObjectFilter>),
    /// Rules 509.1g / 509.1h: the same in any combat this turn ("each
    /// creature it blocked this turn"): the attacker, never the blocker.
    BlockedByThisTurn(Box<ObjectFilter>),
    /// Rule 509.1g: a creature that blocked a creature matching the filter
    /// this turn ("all creatures that blocked this creature this turn"): the
    /// blocker, never the attacker.
    BlockedThisTurn(Box<ObjectFilter>),
    /// Rules 509.1g / 509.1h: a creature that blocked, or was blocked by, a
    /// creature matching the filter this turn (in any combat this turn),
    /// judged by the turn's blocks with that creature as it is now or last
    /// existed ("target creature that blocked or was blocked by a Zombie
    /// this turn").
    BlockedOrBlockedByThisTurn(Box<ObjectFilter>),
    /// The same in this combat only ("one of those creatures", of those a
    /// creature blocked or became blocked by, whatever left combat since).
    BlockedOrBlockedByThisCombat(Box<ObjectFilter>),
    /// Rule 509.1h: an attacking creature no creature was declared to
    /// block, once blockers have been declared (before that, an attacker is
    /// neither blocked nor unblocked).
    Unblocked,
    /// Rule 702.29a: a card being discarded as the cost of a cycling
    /// ability ("if a card ... would be put into your graveyard ... and it
    /// wasn't cycled": `.being_cycled(false)`).
    BeingCycled,
    /// Rules 508.1a / 509.1a: declared as an attacking or blocking creature
    /// this combat; in a cost to attack or block, the creatures being
    /// declared as it's paid included ("unless you tap an untapped creature
    /// you control not declared as an attacking or blocking creature this
    /// combat"), listed here as the cost is paid.
    DeclaredThisCombat(#[serde(default)] Vec<ObjectId>),
    /// Put onto the battlefield by this player, whoever's control it entered
    /// under (rules 116.2a, 608.2c), for a permanent entering now
    /// (`ProposedEvent::Enters`).
    PutOntoBattlefieldBy(ControllerFilter),
    /// Rule 508.1: declared as an attacker this turn ("that attacked this
    /// turn").
    AttackedThisTurn,
    /// Rule 120.1: has dealt combat damage since it entered the
    /// battlefield (`Not`: "that hasn't dealt combat damage yet").
    DealtCombatDamage,
    /// Rule 120.1: has dealt damage, of any kind, since it entered the
    /// battlefield (`Not`: "as long as it hasn't dealt damage yet").
    DealtDamage,
    /// Rule 508.1b: attacking a player matching `player` (relative to the
    /// filter's "you"); with `or_planeswalker`, a planeswalker that player
    /// controls counts too ("attacking you or a planeswalker you
    /// control").
    AttackingPlayer {
        player: ControllerFilter,
        or_planeswalker: bool,
    },
    /// Rules 310.5 / 508.1b: attacking a battle ("if it's attacking a
    /// battle", "whenever this creature attacks a battle").
    AttackingBattle,
    /// Rules 508.1b / 310.5: declared as an attacker attacking a battle
    /// this turn ("as long as it attacked a battle this turn"), whatever
    /// happened to that battle since.
    AttackedBattleThisTurn,
    /// Rules 310.9 / 310.9e: a battle whose protector matches the player
    /// (relative to the filter's "you"): "a battle you protect", "if an
    /// opponent protects it", "each battle they protect".
    ProtectedBy(ControllerFilter),

    // ----- Spells and their targets
    /// Rule 115.9b: a spell or ability one of whose targets, as it is now,
    /// matches this ("a spell that targets a creature you control").
    Targeting(Box<ObjectFilter>),
    /// Rule 115.1: one of its targets is a player matching this.
    TargetingPlayer(ControllerFilter),
    /// Rule 115.9c: it targets only one object or player (however many
    /// times), and that one matches this now.
    TargetsOnly(Box<ObjectFilter>),
    /// "A spell that targets only [a player]" (rule 115.9c): one player was
    /// chosen for all its targets, and that player matches.
    TargetsOnlyPlayer(ControllerFilter),
    /// A spell that targets only a single permanent or player.
    SingleTarget,
    /// Rule 115.7b: a spell "with a single target": exactly one target was
    /// chosen for it (of any kind; the same object chosen twice is two).
    WithSingleTarget,
    /// A spell "with one or more targets": at least one target was chosen
    /// for it, legal or not by now (rule 115.9a looks at the targets chosen
    /// the same way for "with a single target").
    WithTargets,

    // ----- Relative to the source of the spell or ability
    /// See `SourceRelation`.
    Source(SourceRelation),

    // ----- Identity
    /// Exactly one of these objects (a reference bound as an effect runs
    /// or an ability is granted; `Not`: never these).
    ObjectIn(Vec<ObjectId>),
    /// The object at this target index of the resolving spell or ability
    /// (`Not`: "other than that object"). Resolved into `ObjectIn` by the
    /// effect; rule 608.2h: once that object has left its zone its new
    /// object isn't it (400.7).
    IsTarget(usize),
    /// Another permanent the Aura or Equipment at this target index could
    /// become attached to ("attach it to another permanent it can enchant",
    /// "return it to the battlefield attached to a creature you control"):
    /// one it could legally enchant (rules 701.3a, 303.4c) or equip (a
    /// creature, 301.5c), not protected from it (702.16c-d), other than the
    /// one it's attached to now (701.3b: attaching it there does nothing).
    /// Resolved into `ObjectIn` by the effect.
    AttachableBy(usize),
    /// A permanent every object `Objects` denotes could become attached to
    /// ("attach all Auras enchanting target permanent to another
    /// permanent", "return this card to the battlefield attached to a
    /// creature"): each one, as `AttachableBy` judges it (rules 701.3a-b,
    /// 303.4: an Aura it could legally enchant, an Equipment a creature,
    /// none protected from it, not the one it's attached to now); with
    /// nothing denoted, any permanent. Resolved into `ObjectIn` by the
    /// effect.
    AttachableByAll(crate::effect::Objects),
    /// "That could produce any type of mana that [these objects] could
    /// produce" (rule 106.7: with any of their mana abilities, whether or
    /// not its cost can be paid; an object that left the battlefield as it
    /// last existed, 608.2h). Resolved into `ObjectIn` by the effect.
    CouldProduceTypeOf(crate::effect::Objects),
    /// "That could produce {C}" (rule 106.7: `GameState::could_produce`).
    CouldProduce(crate::mana::ManaType),
    /// An Aura that could enchant an object matching the filter ("search
    /// your library for an Aura card that could enchant it"): its enchant
    /// ability (rules 702.5a, 303.4a) allows that object, which has no
    /// protection from it (702.16c), judged as the object is now or, once it
    /// has left the battlefield, as it last existed there (608.2h); with
    /// "this" (`attached_self`), the source as it last existed too.
    CouldEnchant(Box<ObjectFilter>),
    /// One of the object targets (rule 115.1), any index, of the resolving
    /// spell or ability ("each of those creatures with flying"). Resolved
    /// into `ObjectIn` by the effect.
    AmongTargets,
    /// "With the same name as [the object target at this index]" (as it
    /// last existed); resolved into `Name` by the effect.
    SameNameAsTarget(usize),
    /// "With the same name as that spell" (rule 201.2), of the first object
    /// named, as it is now or last existed.
    SameNameAs(Objects),
    /// "The number of times it's been cast from the command zone": the card
    /// the first of those objects is, in whichever zone it was then (each
    /// time another object, 400.7): of the same oracle id and owner. That is
    /// the one card where a deck has no two alike, as a commander's (903.5b).
    SameCardAs(Objects),
    /// "It" / "that creature" (with `Not`: "other than that creature"): one
    /// of those objects.
    Is(Objects),
    /// Rule 400.7j: what one of those objects became by moving once, to a
    /// public zone ("exile enchanted creature and all Auras attached to it
    /// ... return that card": the card the creature became, told apart from
    /// the Auras exiled with it).
    Became(Objects),
    /// "With the same name as a card spliced onto [the spell target at this
    /// index]" (rule 702.47a, the spell as it last existed); resolved into
    /// the names by the effect.
    SameNameAsSplicedOnto(usize),
    /// Rule 611.3a: the object a static ability's effect is being applied
    /// to ("each other creature that shares a creature type with it": the
    /// creature getting the bonus, `Objects::Affected`); resolved into
    /// `ObjectIn` as the amount is computed for it. In the sources of
    /// `StaticAbility::Prevent`, the permanent that would be dealt the
    /// damage.
    Affected,
    /// One of the targets (rule 115.1) of the spell or ability that is the
    /// object at this target index ("whenever you cast a spell that targets
    /// one or more creatures, those creatures ..."): for the one that
    /// triggered the ability, its targets as the ability triggered (603.10a,
    /// 115.7: `StackEntry::triggering_targets`); otherwise as they are now.
    /// Resolved into `ObjectIn` by the effect.
    TargetedBy(#[serde(deserialize_with = "crate::effect::object_or_saved_target")] Objects),
    /// Among the objects the resolving spell or ability last sacrificed /
    /// moved or created / chose ("cards milled this way"; `Not`: "other
    /// than the one just created"). Resolved into `ObjectIn` by the effect.
    Last(LastObjects),

    // ----- Not about the object
    /// Rule 601.2i: a spell that is (or is being cast as) the Nth spell its
    /// controller has cast this turn ("the second spell you cast each turn
    /// costs {2} less": judged as its total cost is determined, 601.2f,
    /// counting it); within `min..=max` ("the second or later": no `max`,
    /// "can't cast more than one spell each turn", 101.2).
    NthSpellThisTurn {
        min: u32,
        max: Option<u32>,
        /// Counting only the spells that match this filter, each judged as
        /// it was cast (601.2i), and this one only if it matches too ("the
        /// first instant or sorcery spell you cast each turn").
        #[serde(default, skip_serializing_if = "Option::is_none")]
        among: Option<Box<ObjectFilter>>,
        /// Counting the spells every player has cast this turn, not only
        /// its controller's ("the second spell cast this turn", 601.2i).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        by_anyone: bool,
    },
    /// `NthSpellThisTurn` with bounds computed as the check is made, for
    /// the filter's "you" and source, or fixed as a resolving effect
    /// applies (rule 608.2h: "you can cast only one more spell this turn"
    /// is the number of spells you've cast this turn plus two, determined
    /// as the effect begins).
    /// "The target of an ability from a [permanent matching the filter]"
    /// (rule 115.1): of an activated or triggered ability on the stack whose
    /// source, as it is or last was, matches.
    TargetOfAbilityFrom(Box<ObjectFilter>),
    /// Rules 115.1 / 707.10e: "[an object] that spell could target": a
    /// legal target, for its controller, of one of the target requirements
    /// of a spell on the stack matching this filter (`IsTarget(i)`: the
    /// spell at that target index, "that spell"). Written with
    /// `ObjectFilter::could_be_targeted_by`.
    LegalTargetOf(Box<ObjectFilter>),
    /// Rule 608.2h: an amount computed for the object judged (its
    /// controller: `PlayerRef::ItsController` / `ControllerFilter::
    /// ItsController`) is at least `min`, as the check is made: "[a
    /// permanent] controlled by a player who was dealt combat damage by
    /// three or more Pirates this turn". Written with
    /// `ObjectFilter::amount_for_it_at_least`.
    AmountForItAtLeast {
        amount: Box<Amount>,
        min: i32,
    },
    NthSpellThisTurnAmount {
        min: Box<Amount>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<Box<Amount>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        among: Option<Box<ObjectFilter>>,
    },
    /// Rule 903.3: it's a commander ("your commander": with `owned_by(You)`,
    /// the commander of your deck). The designation belongs to a card for
    /// the whole game, and only a Commander game has one; this engine plays
    /// none, so no object matches.
    Commander,
    /// Rule 121.1: the last card its owner drew this turn, still the same
    /// object (in their hand): "discard the last card you drew this turn".
    LastDrawnThisTurn,
    /// Rule 609.7a: an object a player may choose as "a source [of damage]
    /// of your choice": a permanent; a spell on the stack; an object
    /// referred to by an object on the stack (its source, its targets, what
    /// it triggered on), by a prevention or redirection shield waiting to
    /// apply, or by a delayed triggered ability waiting to trigger, even if
    /// no longer in the zone it was in; or a face-up object in the command
    /// zone.
    ChoosableDamageSource,
    /// Rules 109.4 / 113.7a / 609.7a: "a source [you] control", for a source
    /// that may have left the zone it was in: controlled by such a player,
    /// or, for an object in a zone where none has a controller, last
    /// controlled by one before it left the battlefield or the stack this
    /// turn (its owner, if it didn't).
    LastControlledBy(ControllerFilter),
    /// Rules 303.4g / 400.4a: a card that could legally be put onto the
    /// battlefield under the control of a player this denotes ("choose one
    /// of the exiled cards and put it onto the battlefield": a player
    /// can't choose one that couldn't, Thieves' Auction's ruling): a
    /// permanent card, and an Aura only while there's something it could
    /// enchant.
    CouldEnterBattlefield(ControllerFilter),

    /// For a permission ("any player may cast ..."): it's for every
    /// player, not only the controller of the permanent granting it.
    /// Matching ignores it.
    ForAnyPlayer,
}

/// How an object relates to the source of the spell or ability using the
/// filter ("this creature", "enchanted creature", "exiled with this", "of
/// the chosen type").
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
pub enum SourceRelation {
    /// The source itself ("this creature"; `Not`: "another"). Rules 201.5 /
    /// 201.5b / 700.7: text naming the object it's on means that object
    /// alone, whatever its name now or whichever object gains the ability.
    Itself,
    /// "Enchanted creature" / "equipped creature": the object the source
    /// is attached to (rules 303.4m, 301.5f).
    EnchantedOrEquipped,
    /// The same in the targets of an ability on the stack: this object, the
    /// one the source was attached to as they were chosen (608.2b), while
    /// it's on the battlefield. The engine puts it there.
    EnchantedOrEquippedThen(ObjectId),
    /// An Aura or Equipment attached to the source ("tap [this Equipment]"
    /// in an ability it grants to the equipped creature).
    AttachedToIt,
    /// An Aura or Equipment that was attached to the source as it last
    /// existed on the battlefield ("an Equipment that was attached to
    /// [this]" once it has left, rule 603.10a), found as `WasAttachedTo`
    /// is. Nothing while the source is on the battlefield.
    WasAttachedToIt,
    /// An Aura or Equipment attached to the object the source is attached
    /// to, the source included ("enchanted creature gets +2/+2 for each Aura
    /// and Equipment attached to it", rules 301.5, 303.4).
    AttachedToSameObject,
    /// A spell or ability on the stack that targets the source ("a spell
    /// that targets this creature"; rule 115.9b: its targets as they are
    /// now).
    TargetsIt,
    /// Was dealt damage by the source this turn (rule 120.3).
    DamagedByIt,
    /// "Blocking or blocked by [this creature]" (rule 509.1g-h).
    InCombatWithIt,
    /// "Attacking the same player or planeswalker as [this creature]" (rule
    /// 508.1b), as the source is attacking now or was as it last existed on
    /// the battlefield (608.2h). A battle is neither (310.5).
    AttackingWhatItAttacks,
    /// "That crewed it this turn" (rule 702.122c: the Vehicle was crewed by
    /// the creatures tapped to pay the cost of its crew ability this turn),
    /// as the objects they are now (400.7).
    CrewedIt,
    /// "Each creature that convoked it" (rule 702.51c: tapped to pay for
    /// mana in the source spell's total cost with convoke), as the objects
    /// they are now: those still on the battlefield (400.7).
    ConvokedIt,
    /// "A Vehicle crewed by [this] this turn" (rule 702.122c): the source
    /// was tapped to pay the object's crew cost this turn (the inverse of
    /// `CrewedIt`).
    CrewedByIt,
    /// "That saddled it this turn" (rule 702.171c: tapped to pay the cost
    /// of its saddle ability this turn), as the objects they are now
    /// (400.7).
    SaddledIt,
    /// "The creature put onto the battlefield with this" (rule 607.2c): one
    /// of the source's linked objects.
    LinkedToIt,
    /// "The creature it haunts" (rule 702.55b): the object the source card
    /// was exiled haunting, whether or not it's still a creature; one that
    /// left the battlefield is judged as it last existed there (603.10a).
    HauntedByIt,
    /// "Exiled with [this]" (rule 607.2a-b): a card the source's linked
    /// ability exiled.
    ExiledWithIt,
    /// "The last creature card exiled with it" (rules 607.2a, 613.7): of the
    /// cards that relation holds for, the creature card exiled last.
    LastCreatureCardExiledWithIt,
    /// "The exiled cards used to craft it" (rule 702.167c): cards in exile
    /// that were exiled to pay the cost of the craft ability that put the
    /// source onto the battlefield (`GameObject::crafted_with`).
    UsedToCraftIt,
    /// "Exiled with this creature's delve ability" (rules 702.66a, 400.7d):
    /// cards in exile that were exiled to pay the delve cost of the spell
    /// the source was (`GameObject::delved`).
    ExiledWithDelve,
    /// "Exiled with this creature" on a permanent that escapes with the
    /// ability saying so (rules 702.138d, 607.2, 400.7d): cards in exile that
    /// were exiled to pay the escape cost of the spell the source was
    /// (`GameObject::exiled_to_escape`).
    ExiledWithEscape,
    /// Rule 111.1: the object whose spell or ability created the source (a
    /// token): "[the card's name]" in a token's ability ("slime counters on
    /// Gutter Grime"), as that object is now (400.7: nothing once it has
    /// left the battlefield). `GameObject::created_by`. In the number a
    /// characteristic-defining ability of the token computes, it's bound as
    /// `Named` when the token is created.
    CreatedIt,
    /// "It", "those creatures" in what an effect says of particular objects
    /// ("target creature can't block this turn"): the objects affected by
    /// the effect whose abilities the source holds
    /// (`Effect::GrantPlayerAbilities::about`). Written with
    /// `ObjectFilter::them()`.
    WhatItsAbout,
    /// Rule 201.5a: this one object, named by an ability another object's
    /// effect gave the source ("this token's power and toughness are each
    /// equal to the number of fade counters on Saproling Burst"), as it is
    /// now (400.7: nothing once it has left the battlefield), whatever
    /// object the ability is on (a copy of that token too).
    Named(ObjectId),
    /// "Of the chosen type": has the creature type the source chose as it
    /// entered (rule 607.2d: linked to that choice; 607.4: every ability
    /// of the source referring to it shares it; 607.5a: no choice, nothing
    /// matches).
    ChosenType,
    /// "Of a type chosen this way": has one of the creature types the
    /// players chose as the spell or ability resolved ("each player chooses
    /// a creature type", rule 101.4); with none chosen, nothing matches.
    TypeChosenThisWay,
    /// "Of the chosen color".
    ChosenColor,
    /// "Shares a color with the mana that land produced" (rules 105.2,
    /// 106.12a): is one of the colors of the mana the triggering event was
    /// about (`ResolutionContext::event_mana`); colorless mana has no color,
    /// nor has a colorless object.
    ColorOfEventMana,
    /// "Of the [second of the two] chosen colors" (rules 614.12a, 105.1:
    /// `EnterChoiceKind::SecondColor`).
    SecondChosenColor,
    /// "Of the chosen card type" (rules 614.12a, 205.2a; no choice, nothing
    /// matches).
    ChosenCardType,
    /// "With the chosen name".
    ChosenName,
    /// "With a name chosen for [this]" (rule 607.2d): any of the names
    /// chosen for the source so far, not only the last.
    AnyNameChosen,
    /// "The last chosen [card]": an object the source remembers choosing
    /// (rule 607.2, `Effect::RememberChosen`).
    RememberedByIt,
    /// "Of the chosen quality": a mana value that is odd or even as the
    /// source chose (rule 607.2f; no choice, nothing matches).
    ChosenParity,
    /// Rule 201.5a: in an ability granted by another object's effect, that
    /// object named by name ("Tap Fishing Pole" in the ability Fishing
    /// Pole grants): the granting object only. Bound into `ObjectIn` as the
    /// ability is granted; on an ability that wasn't granted it means the
    /// source itself.
    Granter,
}

/// The part an object plays in an event (`Predicate::EventsThisTurn`).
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
pub enum EventRole {
    /// What the event is about (`GameEvent::objects`): the permanent dealt
    /// damage, tapped or given counters, the card moved.
    Object,
    /// Its source (`GameEvent::source`): what dealt the damage.
    Source,
}

/// What the resolving spell or ability last did to objects.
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
pub enum LastObjects {
    Sacrificed,
    /// Moved or created.
    Moved,
    Chosen,
    /// Rule 120.3: dealt damage by the last damage instruction ("if a
    /// Dragon is dealt damage this way").
    Damaged,
    /// Rule 608.2c: named by `Effect::TrackObjects` in this resolution
    /// (`Objects::Tracked`).
    Tracked,
    /// Rule 400.7j: the new objects that those `Effect::TrackObjects` named
    /// became when this effect moved them to a public zone ("exile
    /// enchanted creature and all Auras attached to it ... return that
    /// card": the card the creature became, told apart from the Auras
    /// exiled with it).
    TrackedBecame,
}

/// `!predicate` is `Predicate::Not(predicate)`.
impl std::ops::Not for Predicate {
    type Output = Predicate;
    fn not(self) -> Predicate {
        Predicate::Not(Box::new(self))
    }
}

impl Predicate {
    /// The predicate with one `Not` taken off, for grouping the positive
    /// and negative forms of a single-valued concept.
    fn positive(&self) -> &Predicate {
        match self {
            Predicate::Not(inner) => inner,
            p => p,
        }
    }
    /// Whether the two are about the same single-valued concept (either
    /// form): the same variant, and for a keyword ability the same keyword.
    fn same_kind(&self, other: &Predicate) -> bool {
        match (self.positive(), other.positive()) {
            (Predicate::WithKeywordAbility(a), Predicate::WithKeywordAbility(b)) => a == b,
            (a, b) => std::mem::discriminant(a) == std::mem::discriminant(b),
        }
    }
}

/// Reads a predicate, also in the form saved before keyword abilities were
/// one predicate: `"WithWarp"`, `"WithDisguise"` and `"WithFlashback"` are
/// `WithKeywordAbility` of that keyword.
struct SavedPredicate;

impl<'de> serde::de::Visitor<'de> for SavedPredicate {
    type Value = Predicate;

    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a predicate")
    }

    fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Predicate, E> {
        use crate::ability::KeywordAbility as K;
        let legacy = match v {
            "WithWarp" => Some(K::Warp),
            "WithDisguise" => Some(K::Disguise),
            "WithFlashback" => Some(K::Flashback),
            _ => None,
        };
        match legacy {
            Some(k) => Ok(Predicate::WithKeywordAbility(k)),
            None => Predicate::deserialize(serde::de::value::StrDeserializer::new(v)),
        }
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, map: A) -> Result<Predicate, A::Error> {
        Predicate::deserialize(serde::de::value::MapAccessDeserializer::new(map))
    }
}

struct SavedPredicateSeed;

impl<'de> serde::de::DeserializeSeed<'de> for SavedPredicateSeed {
    type Value = Predicate;

    fn deserialize<D: serde::Deserializer<'de>>(self, d: D) -> Result<Predicate, D::Error> {
        d.deserialize_any(SavedPredicate)
    }
}

fn saved_boxed_predicate<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Box<Predicate>, D::Error> {
    serde::de::DeserializeSeed::deserialize(SavedPredicateSeed, d).map(Box::new)
}

fn saved_predicates<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Predicate>, D::Error> {
    struct Predicates;
    impl<'de> serde::de::Visitor<'de> for Predicates {
        type Value = Vec<Predicate>;

        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("a list of predicates")
        }

        fn visit_seq<A: serde::de::SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> Result<Self::Value, A::Error> {
            let mut all = Vec::new();
            while let Some(p) = seq.next_element_seed(SavedPredicateSeed)? {
                all.push(p);
            }
            Ok(all)
        }
    }
    d.deserialize_seq(Predicates)
}

impl ObjectFilter {
    pub fn in_zone(zone: FilterZone) -> Self {
        ObjectFilter { zone, all: vec![] }
    }

    /// No object at all: the sources of the mana that may pay for a spell
    /// that "you can't spend mana to cast"
    /// (`Ability::cant_spend_mana_to_cast`).
    pub fn nothing() -> Self {
        Self::in_zone(FilterZone::Any).with(Predicate::AnyOf(vec![]))
    }

    /// Whether this is [`ObjectFilter::nothing`].
    pub fn is_nothing(&self) -> bool {
        self.all.contains(&Predicate::AnyOf(vec![]))
    }

    // ----- Queries

    /// Whether `p` is one of the filter's (top-level) predicates.
    pub fn has(&self, p: &Predicate) -> bool {
        self.all.contains(p)
    }
    /// Whether it's "enchanted creature" or "equipped creature".
    pub(crate) fn is_enchanted_or_equipped(&self) -> bool {
        self.all.iter().any(|p| {
            matches!(
                p,
                Predicate::Source(
                    SourceRelation::EnchantedOrEquipped
                        | SourceRelation::EnchantedOrEquippedThen(_)
                )
            )
        })
    }
    /// The controller restriction (`Any` if none).
    pub fn controller(&self) -> ControllerFilter {
        self.all
            .iter()
            .find_map(|p| match p {
                Predicate::Controller(c) => Some(*c),
                _ => None,
            })
            .unwrap_or(ControllerFilter::Any)
    }
    /// The (top-level) mana value bounds `(min, max)`.
    pub fn mana_value_bounds(&self) -> (Option<u32>, Option<u32>) {
        self.all
            .iter()
            .find_map(|p| match p {
                Predicate::ManaValue { min, max } => Some((*min, *max)),
                _ => None,
            })
            .unwrap_or((None, None))
    }
    /// "This [object]": the filter means only the source itself.
    pub fn is_itself(&self) -> bool {
        self.has(&Predicate::Source(SourceRelation::Itself))
    }
    /// "Another": the filter excludes the source.
    pub fn is_other(&self) -> bool {
        self.has(&Predicate::Source(SourceRelation::Itself).not())
    }
    /// A permission for every player (`for_any_player`).
    pub fn is_for_any_player(&self) -> bool {
        self.has(&Predicate::ForAnyPlayer)
    }
    /// This filter without the (top-level) predicate `p`.
    pub fn without(mut self, p: &Predicate) -> Self {
        self.all.retain(|q| q != p);
        self
    }

    // ----- Building blocks

    /// Adds a predicate.
    pub fn with(mut self, p: Predicate) -> Self {
        self.all.push(p);
        self
    }
    /// Adds a flag predicate unless it's already there.
    fn flag(mut self, p: Predicate) -> Self {
        if !self.all.contains(&p) {
            self.all.push(p);
        }
        self
    }
    /// Sets a single-valued predicate, replacing an earlier one of its
    /// kind (or its negation).
    fn set(mut self, p: Predicate) -> Self {
        self.all.retain(|q| !q.same_kind(&p));
        self.all.push(p);
        self
    }
    /// Adds to the "at least one of" list of a predicate (`Type`, `Color`,
    /// ...), or starts one.
    fn extend_list<T: Clone>(
        mut self,
        items: &[T],
        get: impl Fn(&mut Predicate) -> Option<&mut Vec<T>>,
        new: impl FnOnce(Vec<T>) -> Predicate,
    ) -> Self {
        if items.is_empty() {
            return self;
        }
        match self.all.iter_mut().find_map(get) {
            Some(list) => list.extend_from_slice(items),
            None => self.all.push(new(items.to_vec())),
        }
        self
    }
    fn mana_value_range(mut self, min: Option<u32>, max: Option<u32>) -> Self {
        let existing = self.all.iter_mut().find_map(|p| match p {
            Predicate::ManaValue { min, max } => Some((min, max)),
            _ => None,
        });
        match existing {
            Some((lo, hi)) => {
                if min.is_some() {
                    *lo = min;
                }
                if max.is_some() {
                    *hi = max;
                }
            }
            None => self.all.push(Predicate::ManaValue { min, max }),
        }
        self
    }
    fn power_range(mut self, toughness: bool, min: Option<i32>, max: Option<i32>) -> Self {
        let existing = self.all.iter_mut().find_map(|p| match (p, toughness) {
            (Predicate::Power { min, max }, false) | (Predicate::Toughness { min, max }, true) => {
                Some((min, max))
            }
            _ => None,
        });
        match existing {
            Some((lo, hi)) => {
                if min.is_some() {
                    *lo = min;
                }
                if max.is_some() {
                    *hi = max;
                }
            }
            None if toughness => self.all.push(Predicate::Toughness { min, max }),
            None => self.all.push(Predicate::Power { min, max }),
        }
        self
    }

    // ----- Zones

    /// Any permanent. Rule 403.2: "creature", "artifact" and so on mean
    /// permanents on the battlefield unless the text names another zone,
    /// so the type builders start from here.
    pub fn permanent() -> Self {
        Self::in_zone(FilterZone::Battlefield)
    }
    pub fn creature() -> Self {
        Self::permanent().with_type(CardType::Creature)
    }
    /// Any spell on the stack.
    pub fn spell() -> Self {
        Self::in_zone(FilterZone::Stack)
    }
    pub fn card_in_graveyard() -> Self {
        Self::in_zone(FilterZone::Graveyard)
    }
    /// Rule 404.2: "the top creature card of your graveyard": the creature
    /// card there with no creature card above it.
    pub fn top_creature_card_of_your_graveyard() -> Self {
        Self::card_in_graveyard()
            .you_own()
            .with_type(CardType::Creature)
            .top_of_graveyard_among(Self::card_in_graveyard().with_type(CardType::Creature))
    }
    pub fn card_in_library() -> Self {
        Self::in_zone(FilterZone::Library)
    }
    pub fn card_in_hand() -> Self {
        Self::in_zone(FilterZone::Hand)
    }
    /// Cards in exile.
    pub fn card_in_exile() -> Self {
        Self::in_zone(FilterZone::Exile)
    }
    /// "A card you own from outside the game" (rule 400.11b): a card of its
    /// owner's sideboard.
    pub fn card_outside_the_game() -> Self {
        Self::in_zone(FilterZone::Outside).you_own()
    }
    /// A basic land card in a library (for searches).
    pub fn basic_land_card_in_library() -> Self {
        Self::card_in_library()
            .with_type(CardType::Land)
            .supertype(Supertype::Basic)
    }
    /// "This card" in its owner's hand ("put this card from your hand onto
    /// the battlefield"): an effect moving it from there makes its ability
    /// work only there (rule 113.6m).
    pub fn this_card_in_hand() -> Self {
        Self::card_in_hand().this()
    }
    /// An emblem (rule 114): "an emblem you own" is `emblem().you_own()`.
    pub fn emblem() -> Self {
        Self::in_zone(FilterZone::Any).with(Predicate::Emblem)
    }
    /// Only the source itself ("this creature gets +2/+1 as long as ...";
    /// rule 700.7: "this [something]" means the object itself).
    /// Rule 111.1: "[the object that created this token]"
    /// (`SourceRelation::CreatedIt`).
    pub fn created_this_token(self) -> Self {
        self.with(Predicate::Source(SourceRelation::CreatedIt))
    }
    pub fn attached_self() -> Self {
        Self::permanent().this()
    }
    /// Rule 201.5a: this filter with "this [object]" meaning `granter`, the
    /// object whose ability granted the text it's in.
    pub(crate) fn naming_granter(mut self, granter: ObjectId) -> Self {
        for p in &mut self.all {
            if *p == Predicate::Source(SourceRelation::Itself) {
                *p = Predicate::ObjectIn(vec![granter]);
            }
        }
        self
    }
    /// The permanent the source is attached to ("enchanted creature").
    pub fn attached() -> Self {
        Self::permanent().with(Predicate::Source(SourceRelation::EnchantedOrEquipped))
    }

    /// Whether it asks for the permanent the source is attached to
    /// ("enchanted creature", `attached`).
    pub(crate) fn is_attached_to_by_source(&self) -> bool {
        self.all
            .contains(&Predicate::Source(SourceRelation::EnchantedOrEquipped))
    }

    // ----- Characteristics

    /// Has this type; several calls (or `any_type`) mean "at least one of".
    pub fn with_type(self, t: CardType) -> Self {
        self.any_type(&[t])
    }
    /// Any of the given types ("artifact or enchantment").
    pub fn any_type(self, types: &[CardType]) -> Self {
        self.extend_list(
            types,
            |p| match p {
                Predicate::Type(v) => Some(v),
                _ => None,
            },
            Predicate::Type,
        )
    }
    /// "Non[type]".
    pub fn not_type(self, t: CardType) -> Self {
        self.with(Predicate::Type(vec![t]).not())
    }
    /// Is this color; several calls mean "at least one of".
    pub fn color(self, c: Color) -> Self {
        self.extend_list(
            &[c],
            |p| match p {
                Predicate::Color(v) => Some(v),
                _ => None,
            },
            Predicate::Color,
        )
    }
    /// "Non[color]".
    pub fn not_color(self, c: Color) -> Self {
        self.with(Predicate::Color(vec![c]).not())
    }
    /// "Exactly two colors" (rules 105.2, 105.5); `Not` of it is "isn't
    /// exactly two colors".
    pub fn exactly_two_colors(self) -> Self {
        self.with(Predicate::ColorCount {
            min: Some(2),
            max: Some(2),
        })
    }
    /// "With [at least `at_least`] activated abilities [that aren't mana
    /// abilities, without `mana_abilities`]" (rules 602.1, 605.1a).
    pub fn with_activated_abilities(self, at_least: u32, mana_abilities: bool) -> Self {
        self.with(Predicate::ActivatedAbilities {
            at_least,
            mana_abilities,
            tap_cost: false,
        })
    }
    /// "That has an activated ability with {T} in its cost" (rules 602.1,
    /// 107.5), mana abilities included.
    pub fn with_tap_ability(self) -> Self {
        self.with(Predicate::ActivatedAbilities {
            at_least: 1,
            mana_abilities: true,
            tap_cost: true,
        })
    }
    /// "Exactly [amount] colors" (rules 105.2, 608.2h: the number computed
    /// as the check is made).
    pub fn color_count_amount(self, amount: Amount) -> Self {
        self.with(Predicate::ColorCountAmount {
            min: Some(Box::new(amount.clone())),
            max: Some(Box::new(amount)),
        })
    }
    /// "Colorless": no color (rule 105.2c).
    pub fn colorless(self) -> Self {
        self.with(Predicate::ColorCount {
            min: None,
            max: Some(0),
        })
    }
    /// "Monocolored": exactly one color (rule 105.2a).
    pub fn monocolored(self) -> Self {
        self.with(Predicate::ColorCount {
            min: Some(1),
            max: Some(1),
        })
    }
    /// "Double-faced card" (rule 712.1).
    pub fn double_faced(self) -> Self {
        self.with(Predicate::DoubleFaced)
    }
    /// The card it is, rather than the permanent or spell, matches `card`
    /// (`Predicate::CardItIs`).
    pub fn card_it_is(self, card: ObjectFilter) -> Self {
        self.with(Predicate::CardItIs(Box::new(card)))
    }
    /// "Transformed permanent" (rule 701.27h).
    pub fn transformed(self) -> Self {
        self.with(Predicate::Transformed)
    }
    /// "Multicolored" (rule 105.2b).
    pub fn multicolored(self) -> Self {
        self.flag(Predicate::Multicolored)
    }
    /// "Modal [spell]" (rule 700.2).
    pub fn modal(self) -> Self {
        self.flag(Predicate::Modal)
    }
    /// Has this subtype; several calls mean "at least one of".
    pub fn subtype(self, s: &str) -> Self {
        self.extend_list(
            &[s.to_string()],
            |p| match p {
                Predicate::Subtype(v) => Some(v),
                _ => None,
            },
            Predicate::Subtype,
        )
    }
    /// Whether only objects with this subtype can match.
    pub(crate) fn requires_subtype(&self, subtype: &str) -> bool {
        self.all.iter().any(|p| match p {
            Predicate::Subtype(any) => any.iter().all(|s| s == subtype),
            Predicate::AnyOf(filters) => filters.iter().all(|f| f.requires_subtype(subtype)),
            _ => false,
        })
    }
    /// "Non-[subtype]".
    pub fn not_subtype(self, s: &str) -> Self {
        self.with(Predicate::Subtype(vec![s.to_string()]).not())
    }
    /// Has this supertype; several calls mean "at least one of".
    pub fn supertype(self, s: Supertype) -> Self {
        self.extend_list(
            &[s],
            |p| match p {
                Predicate::Supertype(v) => Some(v),
                _ => None,
            },
            Predicate::Supertype,
        )
    }
    /// "Non[supertype]" ("nonbasic").
    pub fn not_supertype(self, s: Supertype) -> Self {
        self.with(Predicate::Supertype(vec![s]).not())
    }
    pub fn with_keyword(self, k: Keyword) -> Self {
        self.with(Predicate::Keyword(k))
    }
    pub fn without_keyword(self, k: Keyword) -> Self {
        self.with(Predicate::Keyword(k).not())
    }
    /// "Has [the keyword]" for a keyword counter of that name to be put
    /// somewhere (`Predicate::HasWhatCounterGives`, rule 122.1b).
    pub fn with_what_counter_gives(self, counter: &str) -> Self {
        self.with(Predicate::HasWhatCounterGives(counter.to_string()))
    }
    /// "With toxic" (rule 702.164b: a total toxic value of 1 or more).
    pub fn with_toxic(self) -> Self {
        self.with(Predicate::Toxic)
    }
    pub fn named(self, name: &str) -> Self {
        self.set(Predicate::Name(name.to_string()))
    }
    pub fn max_mana_value(self, mv: u32) -> Self {
        self.mana_value_range(None, Some(mv))
    }
    pub fn min_mana_value(self, mv: u32) -> Self {
        self.mana_value_range(Some(mv), None)
    }
    pub fn mana_value(self, mv: u32) -> Self {
        self.mana_value_range(Some(mv), Some(mv))
    }
    /// "With mana value X or less", X computed for the source's controller.
    pub fn max_mana_value_amount(self, amount: Amount) -> Self {
        self.with(Predicate::ManaValueAmount {
            min: None,
            max: Some(Box::new(amount)),
        })
    }
    /// "With mana value X" (exactly), X computed.
    pub fn mana_value_amount(self, amount: Amount) -> Self {
        self.with(Predicate::ManaValueAmount {
            min: Some(Box::new(amount.clone())),
            max: Some(Box::new(amount)),
        })
    }
    /// "With an even mana value" (zero is even).
    pub fn even_mana_value(self) -> Self {
        self.set(Predicate::ManaValueParity(0))
    }
    /// "With a different name than each [filter]" (rule 201.2c).
    pub fn different_name_from(self, others: ObjectFilter) -> Self {
        self.set(Predicate::DifferentNameFrom(Box::new(others)))
    }

    // ----- Controller

    /// Controlled by a player matching `who`.
    pub fn controlled_by(self, who: ControllerFilter) -> Self {
        self.set(Predicate::Controller(who))
    }
    pub fn you_control(self) -> Self {
        self.set(Predicate::Controller(ControllerFilter::You))
    }
    pub fn opponent_controls(self) -> Self {
        self.set(Predicate::Controller(ControllerFilter::Opponent))
    }
    /// Controlled by "that player or that planeswalker's controller": the
    /// player target at `index`, or the controller of the planeswalker
    /// target there (rule 115.1).
    pub fn controlled_by_target_or_its_controller(self, index: usize) -> Self {
        self.set(Predicate::Controller(
            ControllerFilter::TargetPlayerOrController(index),
        ))
    }
    /// Controlled by "that player" (`Effect::ForEachPlayer`).
    pub fn controlled_by_that_player(self) -> Self {
        self.set(Predicate::Controller(ControllerFilter::ThatPlayer))
    }
    /// "[Cards] in its controller's graveyard" / "[permanents] its
    /// controller controls", "its" being the permanent the source is
    /// attached to (rules 303.4, 301.5).
    pub fn controlled_by_controller_of_attached(self) -> Self {
        self.set(Predicate::Controller(
            ControllerFilter::ControllerOfAttached,
        ))
    }
    /// "[Filter] enchanted player controls" (rule 702.5d).
    pub fn controlled_by_enchanted_player(self) -> Self {
        self.set(Predicate::Controller(ControllerFilter::EnchantedPlayer))
    }
    /// Permanents controlled by the player target at `index`.
    pub fn controlled_by_target(self, index: usize) -> Self {
        self.set(Predicate::Controller(ControllerFilter::TargetPlayer(index)))
    }
    pub fn triggering_player_controls(self) -> Self {
        self.set(Predicate::Controller(ControllerFilter::TriggeringPlayer))
    }
    pub fn dealt_combat_damage_by_source(self) -> Self {
        self.set(Predicate::Controller(
            ControllerFilter::DealtCombatDamageBySource,
        ))
    }
    /// Owned by a player matching `who` (rule 108.3).
    pub fn owned_by(self, who: ControllerFilter) -> Self {
        self.set(Predicate::Owner(who))
    }
    /// "You own" / "your graveyard" for a card that has left it.
    pub fn you_own(self) -> Self {
        self.owned_by(ControllerFilter::You)
    }
    /// "Any player may ...": a permission for every player.
    pub fn for_any_player(self) -> Self {
        self.flag(Predicate::ForAnyPlayer)
    }

    // ----- Status

    fn either(self, p: Predicate, yes: bool) -> Self {
        self.set(if yes { p } else { p.not() })
    }
    /// "With one or more [color] mana symbols in its mana cost".
    pub fn with_mana_symbol(self, color: Color) -> Self {
        self.with(Predicate::ManaSymbolOf(color))
    }
    /// "The Nth spell [its controller] casts each turn" (rule 601.2i).
    pub fn nth_spell_this_turn(self, n: u32) -> Self {
        self.set(Predicate::NthSpellThisTurn {
            min: n,
            max: Some(n),
            among: None,
            by_anyone: false,
        })
    }
    /// "The Nth or later spell [its controller] casts each turn" (rule
    /// 601.2i).
    pub fn nth_or_later_spell_this_turn(self, n: u32) -> Self {
        self.set(Predicate::NthSpellThisTurn {
            min: n,
            max: None,
            among: None,
            by_anyone: false,
        })
    }
    /// "The Nth or later spell [its controller] casts each turn" for a
    /// computed N (rules 601.2i, 608.2h; `Predicate::NthSpellThisTurnAmount`):
    /// "you can cast only one more spell this turn" is
    /// `spell().nth_or_later_spell_this_turn_amount(Amount::Plus(spells
    /// you've cast this turn, 2))` given by a resolving effect.
    pub fn nth_or_later_spell_this_turn_amount(self, n: Amount) -> Self {
        self.set(Predicate::NthSpellThisTurnAmount {
            min: Box::new(n),
            max: None,
            among: None,
        })
    }
    /// "Commander" (rule 903.3; `Predicate::Commander`): "your commander" is
    /// `ObjectFilter::permanent().commander().owned_by(ControllerFilter::You)`.
    pub fn commander(self) -> Self {
        self.with(Predicate::Commander)
    }
    /// "A commander [who] owns on the battlefield or in the command zone"
    /// (rule 903.3d): in no other zone.
    pub fn commander_in_play_or_command_zone(owner: ControllerFilter) -> Self {
        let commander = |zone| Self::in_zone(zone).commander().owned_by(owner);
        Self::in_zone(FilterZone::Any).any_of(vec![
            commander(FilterZone::Battlefield),
            commander(FilterZone::Command),
        ])
    }
    /// "The Nth [`among`] spell [its controller] casts each turn" (rule
    /// 601.2i): counting only the spells matching `among`, which this one
    /// matches too ("the first instant or sorcery spell you cast each
    /// turn", "the first Otter spell other than this you've cast this
    /// turn").
    pub fn nth_among_spells_this_turn(self, n: u32, among: ObjectFilter) -> Self {
        self.set(Predicate::NthSpellThisTurn {
            min: n,
            max: Some(n),
            among: Some(Box::new(among)),
            by_anyone: false,
        })
    }
    /// "The Nth or later [`among`] spell [its controller] casts each turn"
    /// (rule 601.2i): "the second or later noncreature spell".
    pub fn nth_or_later_among_spells_this_turn(self, n: u32, among: ObjectFilter) -> Self {
        self.set(Predicate::NthSpellThisTurn {
            min: n,
            max: None,
            among: Some(Box::new(among)),
            by_anyone: false,
        })
    }
    /// "The Nth spell cast this turn" (rule 601.2i): counting every
    /// player's spells ("target spell that's the second spell cast this
    /// turn").
    pub fn nth_spell_cast_this_turn(self, n: u32) -> Self {
        self.set(Predicate::NthSpellThisTurn {
            min: n,
            max: Some(n),
            among: None,
            by_anyone: true,
        })
    }
    /// "With {X} in its mana cost" (rule 107.3).
    pub fn x_in_mana_cost(self) -> Self {
        self.flag(Predicate::XInManaCost)
    }
    /// "With mana cost {0} or {1}": exactly one of these (rule 202.1).
    pub fn mana_cost_among(self, costs: &[&str]) -> Self {
        let parse = |c: &&str| crate::mana::ManaCost::parse(c).expect("bad mana cost");
        self.with(Predicate::ManaCost(costs.iter().map(parse).collect()))
    }
    /// "With {H} in its mana cost" (rule 107.4f).
    pub fn phyrexian_mana_in_cost(self) -> Self {
        self.flag(Predicate::PhyrexianManaInCost)
    }
    /// "That has an Adventure" (rule 716.2a).
    pub fn with_adventure(self) -> Self {
        self.flag(Predicate::HasAdventure)
    }
    /// "With enchant [quality]" (rule 702.5a).
    pub fn with_enchant(self, what: ObjectFilter) -> Self {
        self.with(Predicate::WithEnchant(Box::new(what)))
    }
    /// "With no abilities" (rules 113.1, 113.12).
    pub fn with_no_abilities(self) -> Self {
        self.flag(Predicate::NoAbilities)
    }
    /// "With one or more counters on it" (any kind, rule 122.1).
    pub fn with_any_counter(self) -> Self {
        self.flag(Predicate::AnyCounter)
    }
    /// "[Spells] you cast from your hand" (rule 601.2a).
    pub fn cast_from_hand(self) -> Self {
        self.flag(Predicate::CastFromHand)
    }
    /// "[Spells] you cast from anywhere other than your hand" (rule 601.2a).
    pub fn not_cast_from_hand(self) -> Self {
        self.with(Predicate::CastFromHand.not())
    }
    /// "[Spells] you cast from [zone]" / "cast from a graveyard" (rule
    /// 601.2a).
    pub fn cast_from(self, zone: FilterZone) -> Self {
        self.set(Predicate::CastFrom(zone))
    }
    /// "[A permanent] you cast" / "[a spell] that player cast" (rule
    /// 601.2a; `Predicate::CastBy`).
    pub fn cast_by(self, who: ControllerFilter) -> Self {
        self.set(Predicate::CastBy(who))
    }
    /// "[Permanents] played by [player]" (rule 601.1a;
    /// `Predicate::PlayedBy`).
    pub fn played_by(self, who: ControllerFilter) -> Self {
        self.set(Predicate::PlayedBy(who))
    }
    /// "Cast for its [keyword] cost" (rule 118.9).
    pub fn alternative_cost_paid(self, cost: crate::action::AlternativeCost) -> Self {
        self.set(Predicate::AlternativeCostPaid(cost))
    }
    pub fn tapped(self, tapped: bool) -> Self {
        self.either(Predicate::Tapped, tapped)
    }
    pub fn token(self, token: bool) -> Self {
        self.either(Predicate::Token, token)
    }
    /// "[That was / wasn't] cycled": being discarded to pay a cycling cost
    /// (rule 702.29a).
    pub fn being_cycled(self, cycled: bool) -> Self {
        self.either(Predicate::BeingCycled, cycled)
    }
    /// Rule 108.2: "card": represented by a card (no token, no copy of a
    /// spell), for a description that names no zone.
    pub fn represented_by_card(self) -> Self {
        self.flag(Predicate::Card)
    }
    pub fn with_counter(self, counter: CounterKind) -> Self {
        self.set(Predicate::Counter(counter))
    }
    /// "With N or more [kind] counters on it" (rule 122.1).
    pub fn with_counters_at_least(self, kind: CounterKind, min: u32) -> Self {
        self.with(Predicate::CountersAtLeast { kind, min })
    }
    pub fn min_power(self, power: i32) -> Self {
        self.power_range(false, Some(power), None)
    }
    pub fn max_power(self, power: i32) -> Self {
        self.power_range(false, None, Some(power))
    }
    pub fn min_toughness(self, toughness: i32) -> Self {
        self.power_range(true, Some(toughness), None)
    }
    pub fn max_toughness(self, toughness: i32) -> Self {
        self.power_range(true, None, Some(toughness))
    }
    /// "With base power and toughness [`power`]/[`toughness`]" (rule 208.4b).
    pub fn base_power_toughness(self, power: i32, toughness: i32) -> Self {
        self.with(Predicate::BasePowerToughness { power, toughness })
    }
    /// "With power greater than its base power" (rule 208.4b).
    pub fn power_above_base(self) -> Self {
        self.flag(Predicate::PowerAboveBase)
    }
    /// "With toughness greater than its power".
    pub fn toughness_above_power(self) -> Self {
        self.flag(Predicate::ToughnessAbovePower)
    }
    /// "Whose power and toughness are equal" / "aren't equal" (rule 208.1).
    pub fn power_equals_toughness(self, equal: bool) -> Self {
        self.either(Predicate::PowerEqualsToughness, equal)
    }
    /// "Controlled continuously since the beginning of [its controller's
    /// most recent] turn" / "came under [its controller's] control this
    /// turn" (rule 302.6).
    pub fn controlled_since_turn_began(self, since: bool) -> Self {
        self.either(Predicate::ControlledSinceTurnBegan, since)
    }
    /// "That has dealt damage" / "that hasn't dealt damage yet" (rule 120.1).
    pub fn dealt_damage(self, dealt: bool) -> Self {
        self.either(Predicate::DealtDamage, dealt)
    }
    /// Attached to an object matching `host` (rules 301.5, 303.4).
    pub fn attached_to(self, host: ObjectFilter) -> Self {
        self.with(Predicate::AttachedTo(Box::new(host)))
    }
    /// Was attached to an object matching `host` as that object last
    /// existed on the battlefield (rule 603.10a), once it has left.
    pub fn was_attached_to(self, host: ObjectFilter) -> Self {
        self.with(Predicate::WasAttachedTo(Box::new(host)))
    }
    /// Something matching `what` is attached to it (rules 301.5, 303.4).
    pub fn has_attached(self, what: ObjectFilter) -> Self {
        self.with(Predicate::HasAttached(Box::new(what)))
    }
    /// "Whose controller controls a [filter] permanent" (rule 110.2).
    pub fn whose_controller_controls(self, filter: ObjectFilter) -> Self {
        self.with(Predicate::ControllerControls(Box::new(filter)))
    }
    /// "Enchanted" / "that isn't enchanted": an Aura is attached to it
    /// (rule 303.4).
    pub fn enchanted(self, enchanted: bool) -> Self {
        let p = Predicate::HasAttached(Box::new(ObjectFilter::permanent().subtype("Aura")));
        self.with(if enchanted { p } else { p.not() })
    }
    /// "Face down" / "face-up" (rule 406.3).
    pub fn face_down(self, face_down: bool) -> Self {
        self.either(Predicate::FaceDown, face_down)
    }
    /// "With mana abilities" (rules 605.1a-b).
    pub fn with_mana_ability(self) -> Self {
        self.flag(Predicate::HasManaAbility)
    }
    /// "With activated abilities" (rule 602.1; mana abilities count):
    /// `with_activated_abilities(1, true)`.
    pub fn with_activated_ability(self) -> Self {
        self.with_activated_abilities(1, true)
    }
    /// "With the greatest mana value among [`among`] its controller
    /// controls" (rule 202.3).
    pub fn greatest_mana_value_among_its_controllers(self, among: ObjectFilter) -> Self {
        self.with(Predicate::GreatestManaValueAmong(Box::new(among)))
    }
    /// "With the same mana value as [an object matching `other`]" (rule
    /// 202.3).
    pub fn same_mana_value_as(self, other: ObjectFilter) -> Self {
        self.with(Predicate::SameManaValueAs(Box::new(other)))
    }
    /// The object a static ability's effect is being applied to ("it",
    /// rule 611.3a).
    pub fn affected(self) -> Self {
        self.flag(Predicate::Affected)
    }
    /// Not the object a static ability's effect is being applied to
    /// ("each other creature", rule 611.3a).
    pub fn not_affected(self) -> Self {
        self.flag(Predicate::Affected.not())
    }
    /// "Prepared" / "isn't prepared" (rule 723.3a); for a spell, "prepared
    /// spell" (723.3d).
    pub fn prepared(self, prepared: bool) -> Self {
        self.either(Predicate::Prepared, prepared)
    }
    /// "Suspected" / "that isn't suspected" (rule 701.60b).
    pub fn suspected(self, suspected: bool) -> Self {
        self.either(Predicate::Suspected, suspected)
    }
    /// "Goaded" / "that isn't goaded" (rule 701.15b).
    pub fn goaded(self, goaded: bool) -> Self {
        self.either(Predicate::Goaded(crate::ability::Who::Any), goaded)
    }
    /// "Harnessed" (rule 701.64b).
    pub fn harnessed(self, harnessed: bool) -> Self {
        self.either(Predicate::Harnessed, harnessed)
    }
    /// "Renowned" / "that isn't renowned" (rule 702.112b).
    pub fn renowned(self, renowned: bool) -> Self {
        self.either(Predicate::Renowned, renowned)
    }
    /// "Monstrous" / "that isn't monstrous" (rule 701.37b).
    pub fn monstrous(self, monstrous: bool) -> Self {
        self.either(Predicate::Monstrous, monstrous)
    }
    /// "A Ring-bearer" (rule 701.54b); "your Ring-bearer" is
    /// `ObjectFilter::your_ring_bearer()`.
    pub fn ring_bearer(self, is_one: bool) -> Self {
        self.either(Predicate::RingBearer, is_one)
    }
    /// "Tribute was [not] paid" (rule 702.104b).
    pub fn tribute_paid(self, paid: bool) -> Self {
        self.either(Predicate::TributePaid, paid)
    }
    /// "Solved" / "not solved" (rule 720.3b).
    pub fn solved(self, solved: bool) -> Self {
        self.either(Predicate::Solved, solved)
    }
    /// "Saddled" / "while saddled" (rule 702.171b).
    pub fn saddled(self, saddled: bool) -> Self {
        self.either(Predicate::Saddled, saddled)
    }
    /// "With [keyword]" / "without [keyword]" for a keyword ability that
    /// isn't a `Keyword` flag ("a card with warp", "if it has unearth"; rule
    /// 702.1, printed or granted).
    pub fn with_keyword_ability(self, keyword: crate::ability::KeywordAbility, with: bool) -> Self {
        self.either(Predicate::WithKeywordAbility(keyword), with)
    }
    /// "With protection from [color]" (rule 702.16a).
    pub fn with_protection_from(self, color: crate::mana::Color) -> Self {
        self.with(Predicate::ProtectionFromColor(color))
    }
    /// "That doesn't have a name" / "that has a name" (rules 201.2a,
    /// 708.2a).
    pub fn nameless(self, nameless: bool) -> Self {
        self.either(Predicate::Nameless, nameless)
    }
    /// "Modified" / "unmodified" (rule 700.9).
    pub fn modified(self, modified: bool) -> Self {
        self.either(Predicate::Modified, modified)
    }
    /// "Equipped" / "unequipped" (rule 301.5a).
    pub fn equipped(self, equipped: bool) -> Self {
        self.either(Predicate::Equipped, equipped)
    }
    /// "That's attached to a permanent" (rule 701.3a).
    pub fn attached_to_permanent(self) -> Self {
        self.with(Predicate::AttachedToPermanent)
    }
    /// "Another permanent [the Aura at target `index`] can enchant" (rules
    /// 701.3a-b).
    pub fn attachable_by(self, index: usize) -> Self {
        self.with(Predicate::AttachableBy(index))
    }
    /// "A permanent every one of [these Auras / this card] could be
    /// attached to" (rules 701.3a-b, 303.4).
    pub fn attachable_by_all(self, what: crate::effect::Objects) -> Self {
        self.with(Predicate::AttachableByAll(what))
    }
    /// "That could produce any type of mana [these] could produce" (rule
    /// 106.7).
    pub fn could_produce_type_of(self, what: crate::effect::Objects) -> Self {
        self.with(Predicate::CouldProduceTypeOf(what))
    }
    /// "That could produce {C}" (rule 106.7).
    pub fn could_produce(self, mana: crate::mana::ManaType) -> Self {
        self.with(Predicate::CouldProduce(mana))
    }
    /// "An Aura card that could enchant [an object matching `what`]"
    /// (rules 702.5a, 303.4a).
    pub fn could_enchant(self, what: ObjectFilter) -> Self {
        self.with(Predicate::CouldEnchant(Box::new(what)))
    }
    /// "Each of those [targets]" (rule 115.1).
    pub fn among_targets(self) -> Self {
        self.with(Predicate::AmongTargets)
    }
    /// "If it was cast" (rule 601.2i), by whoever; "if you cast it" is
    /// `cast_by(ControllerFilter::You)`.
    pub fn was_cast(self) -> Self {
        self.flag(Predicate::WasCast)
    }
    /// "A kicked spell" (rule 702.33d).
    pub fn kicked(self) -> Self {
        self.flag(Predicate::Kicked)
    }
    /// "Cast using teamwork" (rule 702.194b).
    pub fn cast_using_teamwork(self) -> Self {
        self.flag(Predicate::CastUsingTeamwork)
    }
    /// "Another player spent mana to cast it" (rules 601.2h, 702.132a).
    pub fn another_player_spent_mana(self) -> Self {
        self.flag(Predicate::AnotherPlayerSpentMana)
    }
    /// "And it wasn't cast" (rule 601.2i).
    pub fn not_cast(self) -> Self {
        self.with(Predicate::WasCast.not())
    }
    /// "Exiled by an ability you controlled".
    pub fn exiled_by_your_ability(self) -> Self {
        self.flag(Predicate::ExiledByYourAbility)
    }
    pub fn entered_zone_this_turn(self) -> Self {
        self.flag(Predicate::EnteredZoneThisTurn)
    }
    /// Only cards that could legally be put onto the battlefield under the
    /// control of a player `under` denotes (rules 303.4g, 400.4a).
    pub fn could_enter_battlefield(self, under: ControllerFilter) -> Self {
        self.with(Predicate::CouldEnterBattlefield(under))
    }
    /// Only the top card of a library.
    pub fn top_of_library(self) -> Self {
        self.flag(Predicate::TopOfLibrary)
    }
    /// Only the bottom card of a library (`false`: all but it, rule 401.1).
    pub fn bottom_of_library(self, bottom: bool) -> Self {
        self.either(Predicate::BottomOfLibrary, bottom)
    }
    /// "That started the turn untapped".
    pub fn untapped_at_turn_start(self) -> Self {
        self.flag(Predicate::UntappedAtTurnStart)
    }
    /// "That was dealt excess damage this turn" (rule 120.10).
    pub fn excess_damage_this_turn(self) -> Self {
        self.flag(Predicate::ExcessDamageThisTurn)
    }
    /// At least one event matching `event` happened this turn with this
    /// object as its `role` (rule 700.1).
    pub fn events_this_turn(self, event: crate::event::EventFilter, role: EventRole) -> Self {
        self.with(Predicate::EventsThisTurn {
            event: Box::new(event),
            role,
            min: 1,
            max: None,
            window: crate::event::Window::ThisTurn,
        })
    }
    /// `events_this_turn` over another window of events: "[that was] put
    /// there this combat" (`Window::ThisCombat`, rule 506.1).
    pub fn events_during(
        self,
        event: crate::event::EventFilter,
        role: EventRole,
        window: crate::event::Window,
    ) -> Self {
        self.with(Predicate::EventsThisTurn {
            event: Box::new(event),
            role,
            min: 1,
            max: None,
            window,
        })
    }
    /// "That dealt damage this turn" (rule 120.1: it was the source).
    pub fn that_dealt_damage_this_turn(self) -> Self {
        self.events_this_turn(
            crate::event::EventFilter::new(crate::event::EventKind::DamageDealt),
            EventRole::Source,
        )
    }
    /// "That was dealt damage this turn" (rule 120.1: it was dealt to it).
    pub fn was_dealt_damage_this_turn(self) -> Self {
        self.events_this_turn(
            crate::event::EventFilter::new(crate::event::EventKind::DamageDealt),
            EventRole::Object,
        )
    }
    /// "That were put there from the battlefield this turn" (rule 400.7: a
    /// card in a graveyard, as the object it became).
    pub fn put_into_graveyard_from_battlefield_this_turn(self) -> Self {
        self.events_this_turn(
            crate::event::EventFilter::new(crate::event::EventKind::ZoneChange)
                .from(FilterZone::Battlefield)
                .to(FilterZone::Graveyard),
            EventRole::Object,
        )
    }
    /// "With power [amount] or less".
    pub fn max_power_amount(self, amount: Amount) -> Self {
        self.with(Predicate::PowerAmount {
            min: None,
            max: Some(Box::new(amount)),
        })
    }
    /// "With power [amount] or greater".
    pub fn min_power_amount(self, amount: Amount) -> Self {
        self.with(Predicate::PowerAmount {
            min: Some(Box::new(amount)),
            max: None,
        })
    }
    /// "With toughness [amount] or less".
    pub fn max_toughness_amount(self, amount: Amount) -> Self {
        self.with(Predicate::ToughnessAmount {
            min: None,
            max: Some(Box::new(amount)),
        })
    }
    /// "With total power and toughness equal to [amount]" (rules 208.1,
    /// 608.2h).
    pub fn power_plus_toughness_amount(self, amount: Amount) -> Self {
        self.with(Predicate::PowerPlusToughness {
            min: Some(Box::new(amount.clone())),
            max: Some(Box::new(amount)),
        })
    }
    /// "With total power and toughness N or less".
    pub fn max_power_plus_toughness(self, max: i32) -> Self {
        self.with(Predicate::PowerPlusToughness {
            min: None,
            max: Some(Box::new(Amount::Fixed(max))),
        })
    }
    /// "With the greatest power among creatures [its controller] controls".
    pub fn greatest_power_among_its_controllers(self) -> Self {
        self.flag(Predicate::GreatestPowerAmongItsControllers)
    }
    /// "That shares a [quality] with [an object matching `with`]". For a
    /// permanent that has left ("with the sacrificed permanent", "with it"
    /// once it died), `with` is `permanent().among(..)`: it's judged as it
    /// last existed on the battlefield (rule 608.2h). In any other zone, a
    /// card is judged as it is there.
    pub fn shares(self, quality: SharedQuality, with: ObjectFilter) -> Self {
        self.with(Predicate::Shares {
            quality,
            with: Box::new(with),
            same_controller: false,
            with_each: false,
        })
    }
    /// "That shares a [quality] with each [object matching `with`]" (rule
    /// 205.3m: it may share a different one with each).
    pub fn shares_with_each(self, quality: SharedQuality, with: ObjectFilter) -> Self {
        self.with(Predicate::Shares {
            quality,
            with: Box::new(with),
            same_controller: false,
            with_each: true,
        })
    }
    /// "That shares a [quality] with [an object of an event matching
    /// `event` in `window`]": "with the same name as a spell that was cast
    /// this turn" (rule 201.2).
    pub fn shares_with_events(
        self,
        quality: SharedQuality,
        event: crate::event::EventFilter,
        window: crate::event::Window,
    ) -> Self {
        self.with(Predicate::SharesWithEvents {
            quality,
            event: Box::new(event),
            window,
        })
    }
    /// "That shares a [quality] with [an object matching `with`] its
    /// controller controls" (each object against its own controller's).
    pub fn shares_with_its_controllers(self, quality: SharedQuality, with: ObjectFilter) -> Self {
        self.with(Predicate::Shares {
            quality,
            with: Box::new(with),
            same_controller: true,
            with_each: false,
        })
    }

    // ----- Combat

    /// "Blocking [a creature matching]" (rule 509.1g).
    pub fn blocking(self, attacker: ObjectFilter) -> Self {
        self.with(Predicate::Blocking(Box::new(attacker)))
    }

    /// "Blocking" (rule 509.1g): blocking anything at all, an attacker that
    /// has since left combat or stopped being a creature included (506.4).
    pub fn is_blocking(self) -> Self {
        self.blocking(ObjectFilter::in_zone(FilterZone::Any))
    }

    /// "Banded with [a creature matching]" (rule 702.22c).
    pub fn banded_with(self, other: ObjectFilter) -> Self {
        self.with(Predicate::BandedWith(Box::new(other)))
    }

    /// "Blocked by [a creature matching]" (rules 509.1g, 506.4): being
    /// blocked by it now.
    pub fn being_blocked_by(self, blocker: ObjectFilter) -> Self {
        self.with(Predicate::BeingBlockedBy(Box::new(blocker)))
    }

    /// "Blocked by [a creature matching] this combat" (rules 509.1h,
    /// 506.4), also once either has left combat.
    pub fn blocked_by(self, blocker: ObjectFilter) -> Self {
        self.with(Predicate::BlockedBy(Box::new(blocker)))
    }

    /// "Blocked by [a creature matching] this turn" (rules 509.1g, 509.1h).
    pub fn blocked_by_this_turn(self, blocker: ObjectFilter) -> Self {
        self.with(Predicate::BlockedByThisTurn(Box::new(blocker)))
    }

    /// "That blocked [a creature matching] this turn" (rule 509.1g).
    pub fn blocked_this_turn(self, attacker: ObjectFilter) -> Self {
        self.with(Predicate::BlockedThisTurn(Box::new(attacker)))
    }

    /// "That blocked or was blocked by [a creature matching] this turn"
    /// (rules 509.1g, 509.1h).
    pub fn blocked_or_blocked_by_this_turn(self, other: ObjectFilter) -> Self {
        self.with(Predicate::BlockedOrBlockedByThisTurn(Box::new(other)))
    }

    /// "That blocked or was blocked by [a creature matching] this combat"
    /// (rules 509.1g, 509.1h).
    pub fn blocked_or_blocked_by_this_combat(self, other: ObjectFilter) -> Self {
        self.with(Predicate::BlockedOrBlockedByThisCombat(Box::new(other)))
    }

    pub fn attacking(self) -> Self {
        self.set(Predicate::Attacking)
    }
    /// "That's attacking alone" (rule 506.5).
    pub fn attacking_alone(self) -> Self {
        self.flag(Predicate::AttackingAlone)
    }
    /// "That's blocking alone" (rule 506.5).
    pub fn blocking_alone(self) -> Self {
        self.flag(Predicate::BlockingAlone)
    }
    /// "attacking or blocking creature".
    pub fn in_combat(self) -> Self {
        self.set(Predicate::InCombat)
    }
    /// "Unblocked" (an attacking creature no creature blocked, 509.1h).
    pub fn unblocked(self) -> Self {
        self.set(Predicate::Unblocked)
    }
    /// "Declared as an attacking or blocking creature this combat" (`true`)
    /// / "not declared as ..." (`false`).
    pub fn declared_this_combat(self, declared: bool) -> Self {
        self.either(Predicate::DeclaredThisCombat(vec![]), declared)
    }
    /// "[Permanent] a player puts onto the battlefield".
    pub fn put_onto_battlefield_by(self, who: ControllerFilter) -> Self {
        self.with(Predicate::PutOntoBattlefieldBy(who))
    }
    /// "That attacked this turn".
    pub fn attacked_this_turn(self) -> Self {
        self.flag(Predicate::AttackedThisTurn)
    }
    /// "That has dealt combat damage" (`true`) / "that hasn't dealt combat
    /// damage yet" (`false`), since it entered the battlefield.
    pub fn dealt_combat_damage(self, dealt: bool) -> Self {
        self.either(Predicate::DealtCombatDamage, dealt)
    }
    /// "Attacking [player]" (rule 508.1b): attacking a player matching
    /// `player`, not a planeswalker.
    pub fn attacking_player(self, player: ControllerFilter) -> Self {
        self.set(Predicate::AttackingPlayer {
            player,
            or_planeswalker: false,
        })
    }
    /// "Attacking a battle" (rules 310.5, 508.1b).
    pub fn attacking_battle(self) -> Self {
        self.set(Predicate::AttackingBattle)
    }
    /// "That attacked a battle this turn" (rules 508.1b, 310.5).
    pub fn attacked_battle_this_turn(self) -> Self {
        self.flag(Predicate::AttackedBattleThisTurn)
    }
    /// "[A battle] [player] protect(s)" (rules 310.9, 310.9e): its
    /// protector matches `player`.
    pub fn protected_by(self, player: ControllerFilter) -> Self {
        self.set(Predicate::ProtectedBy(player))
    }
    /// "Attacking you or a planeswalker you control" (rule 508.1b).
    pub fn attacking_you_or_your_planeswalker(self) -> Self {
        self.set(Predicate::AttackingPlayer {
            player: ControllerFilter::You,
            or_planeswalker: true,
        })
    }

    // ----- Spells and targets

    /// "A spell that targets [something]" (rule 115.9b).
    pub fn targeting(self, what: ObjectFilter) -> Self {
        self.set(Predicate::Targeting(Box::new(what)))
    }
    /// "A spell that targets [a player]" (rule 115.1).
    pub fn targeting_player(self, player: ControllerFilter) -> Self {
        self.set(Predicate::TargetingPlayer(player))
    }
    /// "That targets only a single permanent or player".
    pub fn single_target(self) -> Self {
        self.flag(Predicate::SingleTarget)
    }
    /// "[Spell] with a single target" (rule 115.7b).
    pub fn with_single_target(self) -> Self {
        self.flag(Predicate::WithSingleTarget)
    }
    /// A spell "with one or more targets".
    pub fn with_targets(self) -> Self {
        self.flag(Predicate::WithTargets)
    }
    /// "That targets only [a single object matching `only`]" (rule 115.9c).
    pub fn targets_only(self, only: ObjectFilter) -> Self {
        self.set(Predicate::TargetsOnly(Box::new(only)))
    }
    /// "That targets only [a player]" (rule 115.9c).
    pub fn targets_only_player(self, player: ControllerFilter) -> Self {
        self.set(Predicate::TargetsOnlyPlayer(player))
    }

    // ----- Logic

    /// Any of the given filters ("artifact, enchantment, or creature with
    /// flying"); the rest of this filter still applies.
    pub fn any_of(self, alternatives: Vec<ObjectFilter>) -> Self {
        if alternatives.is_empty() {
            return self;
        }
        self.with(Predicate::AnyOf(alternatives))
    }
    /// Historic (rule 700.6): legendary, an artifact, or a Saga.
    pub fn historic(self) -> Self {
        let any = || ObjectFilter::in_zone(FilterZone::Any);
        self.any_of(vec![
            any().supertype(Supertype::Legendary),
            any().with_type(CardType::Artifact),
            any().subtype("Saga"),
        ])
    }
    /// "That aren't [something]": must not match this.
    pub fn except(self, what: ObjectFilter) -> Self {
        self.with(Predicate::AnyOf(vec![what]).not())
    }

    // ----- Relative to the source

    fn source(self, relation: SourceRelation) -> Self {
        self.flag(Predicate::Source(relation))
    }
    /// Only the source itself ("this spell", "this creature").
    pub fn this(self) -> Self {
        self.source(SourceRelation::Itself)
    }
    /// Whether the filter denotes only the source itself ("this
    /// permanent"), as opposed to a general subset of objects that may
    /// include it (rule 614.12).
    pub fn is_only_itself(&self) -> bool {
        self.all
            .contains(&Predicate::Source(SourceRelation::Itself))
    }
    /// "Another"/"other": not the source of the spell or ability.
    pub fn other(self) -> Self {
        self.flag(Predicate::Source(SourceRelation::Itself).not())
    }
    /// Attached to the source ("an Equipment attached to this creature").
    pub fn attached_to_this(self) -> Self {
        self.source(SourceRelation::AttachedToIt)
    }
    /// "That was attached to [this]", the source having left the
    /// battlefield (rule 603.10a).
    pub fn was_attached_to_this(self) -> Self {
        self.source(SourceRelation::WasAttachedToIt)
    }
    /// Attached to what the source is attached to ("each Aura and
    /// Equipment attached to [enchanted creature]"), the source included.
    pub fn attached_to_same_object(self) -> Self {
        self.source(SourceRelation::AttachedToSameObject)
    }
    /// A spell that targets the source.
    pub fn targeting_source(self) -> Self {
        self.source(SourceRelation::TargetsIt)
    }
    /// Dealt damage by the source this turn.
    pub fn damaged_by_source(self) -> Self {
        self.source(SourceRelation::DamagedByIt)
    }
    /// "Blocking or blocked by [this creature]".
    pub fn in_combat_with_source(self) -> Self {
        self.source(SourceRelation::InCombatWithIt)
    }
    /// "Attacking the same player or planeswalker as [this creature]" (rule
    /// 508.1b).
    pub fn attacking_what_source_attacks(self) -> Self {
        self.source(SourceRelation::AttackingWhatItAttacks)
    }
    /// "That crewed it this turn" (rule 702.122c).
    pub fn crewed_source(self) -> Self {
        self.source(SourceRelation::CrewedIt)
    }
    /// "That convoked it" (rule 702.51c).
    pub fn convoked_source(self) -> Self {
        self.source(SourceRelation::ConvokedIt)
    }
    /// "Crewed by [this] this turn" (rule 702.122c).
    pub fn crewed_by_source(self) -> Self {
        self.source(SourceRelation::CrewedByIt)
    }
    /// "That saddled it this turn" (rule 702.171c).
    pub fn saddled_source(self) -> Self {
        self.source(SourceRelation::SaddledIt)
    }
    /// "Put onto the battlefield with this" (rule 607.2c).
    pub fn linked_to_source(self) -> Self {
        self.source(SourceRelation::LinkedToIt)
    }
    /// "The creature it haunts" (rule 702.55b).
    pub fn haunted_by_source(self) -> Self {
        self.source(SourceRelation::HauntedByIt)
    }
    /// "Exiled with this" (rule 607.2).
    pub fn exiled_with_source(self) -> Self {
        self.source(SourceRelation::ExiledWithIt)
    }
    /// "The last creature card exiled with it".
    pub fn last_creature_card_exiled_with_source(self) -> Self {
        self.source(SourceRelation::LastCreatureCardExiledWithIt)
    }
    /// "The exiled cards used to craft [this]" (rule 702.167c): cards in
    /// exile used to pay the cost of the craft ability that put the source
    /// onto the battlefield.
    pub fn used_to_craft_it() -> Self {
        Self::card_in_exile().source(SourceRelation::UsedToCraftIt)
    }
    /// "A card exiled with this creature's delve ability" (rules 702.66a,
    /// 400.7d).
    pub fn exiled_with_delve() -> Self {
        Self::card_in_exile().source(SourceRelation::ExiledWithDelve)
    }
    /// "Cards exiled with this creature": those that paid the escape cost it
    /// escaped for (rules 702.138d, 400.7d).
    pub fn exiled_with_escape() -> Self {
        Self::card_in_exile().source(SourceRelation::ExiledWithEscape)
    }
    /// "Of the chosen type" (the source's as-enters choice).
    pub fn chosen_type(self) -> Self {
        self.source(SourceRelation::ChosenType)
    }
    /// "Of a type chosen this way" (every type chosen as this resolved).
    pub fn type_chosen_this_way(self) -> Self {
        self.source(SourceRelation::TypeChosenThisWay)
    }
    /// "Shares a color with the mana that land produced" (rules 105.2,
    /// 106.12a), in an ability that triggers on a permanent being tapped for
    /// mana.
    pub fn sharing_color_with_mana_produced(self) -> Self {
        self.source(SourceRelation::ColorOfEventMana)
    }
    /// "The last chosen [card]" (rule 607.2, `Effect::RememberChosen`).
    pub fn remembered_by_source(self) -> Self {
        self.source(SourceRelation::RememberedByIt)
    }
    /// "Of the chosen color".
    pub fn chosen_color(self) -> Self {
        self.source(SourceRelation::ChosenColor)
    }
    /// "Of the second chosen color" ("choose two colors", rule 105.1).
    pub fn second_chosen_color(self) -> Self {
        self.source(SourceRelation::SecondChosenColor)
    }
    /// "Of the chosen card type".
    pub fn chosen_card_type(self) -> Self {
        self.source(SourceRelation::ChosenCardType)
    }
    /// "With the chosen name".
    pub fn chosen_name(self) -> Self {
        self.source(SourceRelation::ChosenName)
    }
    /// "With a name chosen for [this]": any chosen for it so far.
    pub fn any_name_chosen(self) -> Self {
        self.source(SourceRelation::AnyNameChosen)
    }
    /// "Mana value of the chosen quality" (odd or even, rule 607.2f).
    pub fn chosen_parity(self) -> Self {
        self.source(SourceRelation::ChosenParity)
    }
    /// Rule 201.5a: the object that granted this ability, named in it.
    pub fn granting_source(self) -> Self {
        self.source(SourceRelation::Granter)
    }
    /// Rule 201.5a: this filter with its reference to the granting object
    /// bound to `granter` (if the ability was granted).
    pub fn bound_to_granter(&self, granter: Option<ObjectId>) -> ObjectFilter {
        let mut f = self.clone();
        if let Some(granter) = granter {
            crate::walk::each_predicate(&mut f, &mut |p| {
                if *p == Predicate::Source(SourceRelation::Granter) {
                    *p = Predicate::ObjectIn(vec![granter]);
                }
            });
        }
        f
    }

    /// Rule 107.3a: whether a restriction here names X ("with mana value
    /// X"), so a cost with this filter has its X announced.
    pub fn names_x(&self) -> bool {
        let mut fixed = self.clone();
        fixed.fix_x(0);
        fixed != *self
    }

    /// Rules 107.3a / 602.2b: an activated ability's X is chosen as it's
    /// activated and keeps that value; a restriction naming X ("with mana
    /// value X") reads the chosen number from then on, however the source's
    /// own X is set.
    pub fn fix_x(&mut self, x: u32) {
        crate::walk::each_amount(self, &mut |a| {
            if *a == Amount::X {
                *a = Amount::Fixed(x as i32);
            }
        });
    }

    /// Rules 603.3d / 608.2h: `Amount::EventAmount` in this filter fixed to
    /// the triggering event's amount as the ability is put on the stack
    /// ("target creature card with mana value X or less, where X is the
    /// damage dealt").
    pub fn fix_event_amount(&mut self, n: i32) {
        crate::walk::each_amount(self, &mut |a| {
            if *a == Amount::EventAmount {
                *a = Amount::Fixed(n);
            }
        });
    }

    // ----- References resolved as an effect runs

    /// "Other [than the object at target index `index`]".
    pub fn other_than_target(self, index: usize) -> Self {
        self.with(Predicate::IsTarget(index).not())
    }
    /// "Other [than those objects]".
    pub fn other_than(self, what: Objects) -> Self {
        self.with(Predicate::Is(what).not())
    }
    /// Only the cards those objects became by moving once
    /// (`Predicate::Became`).
    pub fn became(self, what: Objects) -> Self {
        self.with(Predicate::Became(what))
    }
    /// The objects an effect says something of (`Effect::rule_about`).
    pub fn them() -> Self {
        Self::in_zone(FilterZone::Any).source(SourceRelation::WhatItsAbout)
    }
    /// Only those objects ("the chosen creature", "from among them").
    pub fn among(self, what: Objects) -> Self {
        self.with(Predicate::Is(what))
    }
    /// "Those [objects]": the targets of that spell (rule 115.1).
    pub fn targeted_by(self, spell: Objects) -> Self {
        self.set(Predicate::TargetedBy(spell))
    }
    /// "With the same name as [that object]".
    pub fn same_name_as(self, what: Objects) -> Self {
        self.set(Predicate::SameNameAs(what))
    }
    /// The card that object is, as another object it was
    /// (`Predicate::SameCardAs`).
    pub fn same_card_as(self, what: Objects) -> Self {
        self.set(Predicate::SameCardAs(what))
    }
    pub fn same_name_as_target(self, index: usize) -> Self {
        self.set(Predicate::SameNameAsTarget(index))
    }
    /// Rules 115.1 / 707.10e: objects the spell matching `spell` could
    /// target ("other creatures that spell could target").
    pub fn could_be_targeted_by(self, spell: ObjectFilter) -> Self {
        self.with(Predicate::LegalTargetOf(Box::new(spell)))
    }
    /// Rule 608.2h: an amount computed for each object judged (about its
    /// controller, `PlayerRef::ItsController`) is at least `min`.
    pub fn amount_for_it_at_least(self, amount: Amount, min: i32) -> Self {
        self.with(Predicate::AmountForItAtLeast {
            amount: Box::new(amount),
            min,
        })
    }
    /// Rule 404.2: with no card matching `among` above it in its graveyard
    /// ("the top [among] of [a graveyard]").
    pub fn top_of_graveyard_among(self, among: ObjectFilter) -> Self {
        self.none_in_its_graveyard(Quantity::CardsAboveIt(among))
    }
    /// Rule 404.2: with no card matching `among` below it in its graveyard
    /// ("the bottom [among] of [a graveyard]").
    pub fn bottom_of_graveyard_among(self, among: ObjectFilter) -> Self {
        self.none_in_its_graveyard(Quantity::CardsBelowIt(among))
    }
    fn none_in_its_graveyard(self, cards: Quantity) -> Self {
        let amount = Amount::Quantity {
            of: crate::effect::Objects::Affected,
            what: cards,
        };
        self.with(
            Predicate::AmountForItAtLeast {
                amount: Box::new(amount),
                min: 1,
            }
            .not(),
        )
    }
    /// Never these objects.
    pub fn excluding(self, ids: Vec<ObjectId>) -> Self {
        self.with(Predicate::ObjectIn(ids).not())
    }
}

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
pub enum TargetFilter {
    Object(ObjectFilter),
    Player(ControllerFilter),
    /// "any target": a creature, player, planeswalker or battle (rule 115.4).
    AnyTarget,
    /// "target player or planeswalker".
    PlayerOrPlaneswalker,
    /// "Target [activated or triggered / triggered] ability [you control]
    /// [from a [quality] source]" (rule 115.1d: an ability on the stack;
    /// mana abilities never are, 605.3b): its controller must match
    /// `controller` (relative to the chooser), and its source (as it is, or
    /// as it last existed) `source`.
    StackAbility {
        #[serde(default = "ControllerFilter::any")]
        controller: ControllerFilter,
        #[serde(default)]
        triggered_only: bool,
        /// "Target activated ability" (rule 115.1d): only an activated
        /// ability (never a mana ability, 605.3b).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        activated_only: bool,
        /// "Target loyalty ability" (rule 606.1: an activated ability with a
        /// loyalty symbol in its cost).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        loyalty_only: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<ObjectFilter>,
        /// "[Ability] with a single target" (rule 115.7b): exactly one
        /// target was chosen for it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        single_target: bool,
        /// "[Ability] with one or more targets": at least one target was
        /// chosen for it, legal or not by now (as rule 115.9a).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        with_targets: bool,
        /// "[Ability] that targets [objects] or [player]" (rule 115.9b: its
        /// targets as they are now; one no longer in the zone it was
        /// expected in, or a player no longer in the game, is ignored): one
        /// of its targets matches; `None` for any ability.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        targeting: Option<AbilityTargeting>,
    },
    /// "Target [A], [B], or [C]" where they are different kinds of things
    /// (rule 115.1: "target instant spell, sorcery spell, or triggered
    /// ability"): legal if it's legal for any of these.
    AnyOf(Vec<TargetFilter>),
    /// Legal only if it's legal for each of these ("the new target must be
    /// a player", rule 115.7: what the spell can target, and a player).
    AllOf(Vec<TargetFilter>),
    /// "Target player who [condition]" (rules 115.1, 601.2c; checked again
    /// on resolution, 608.2b): a player `who` matches for whom `condition`
    /// holds, judged with `PlayerRef::ThatPlayer` /
    /// `ControllerFilter::ThatPlayer` bound to that player ("target player
    /// who lost life this turn"). Written with `TargetSpec::player_who`.
    /// With `only_as_chosen` ("choose target opponent who has more life
    /// than you do as you activate this ability"), the condition is asked
    /// only as the target is chosen, not on resolution.
    PlayerWhere {
        who: ControllerFilter,
        condition: Box<crate::effect::Condition>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        only_as_chosen: bool,
    },
}

/// Rule 115.9b: what "an ability that targets [something]" asks of its
/// targets: one of them is an object matching `objects` or a player
/// matching `players` ("that targets you or a creature you control").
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
pub struct AbilityTargeting {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub objects: Option<ObjectFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub players: Option<ControllerFilter>,
    /// "That targets only [something]" (rule 115.9c): one object or player
    /// was chosen for all its targets, and that one matches.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub only: bool,
}

impl TargetFilter {
    /// "Target activated or triggered ability [controlled by ...]" (rule
    /// 115.1d), narrowed by `.triggered_only()`, `.from_source(..)`,
    /// `.with_single_target()` and `.that_targets(..)`.
    pub fn stack_ability(controller: ControllerFilter) -> TargetFilter {
        TargetFilter::StackAbility {
            controller,
            triggered_only: false,
            activated_only: false,
            loyalty_only: false,
            source: None,
            single_target: false,
            with_targets: false,
            targeting: None,
        }
    }
    fn stack_ability_mut(mut self, f: impl FnOnce(&mut TargetFilter)) -> TargetFilter {
        assert!(
            matches!(self, TargetFilter::StackAbility { .. }),
            "a stack-ability builder on another target filter"
        );
        f(&mut self);
        self
    }
    /// "Target triggered ability".
    pub fn triggered_only(self) -> TargetFilter {
        self.stack_ability_mut(|t| {
            if let TargetFilter::StackAbility { triggered_only, .. } = t {
                *triggered_only = true;
            }
        })
    }
    /// "Target activated ability" (rule 115.1d).
    pub fn activated_only(self) -> TargetFilter {
        self.stack_ability_mut(|t| {
            if let TargetFilter::StackAbility { activated_only, .. } = t {
                *activated_only = true;
            }
        })
    }
    /// "Target loyalty ability" (rule 606.1).
    pub fn loyalty_only(self) -> TargetFilter {
        self.stack_ability_mut(|t| {
            if let TargetFilter::StackAbility { loyalty_only, .. } = t {
                *loyalty_only = true;
            }
        })
    }
    /// "... from a [quality] source".
    pub fn from_source(self, filter: ObjectFilter) -> TargetFilter {
        self.stack_ability_mut(|t| {
            if let TargetFilter::StackAbility { source, .. } = t {
                *source = Some(filter);
            }
        })
    }
    /// "... with a single target" (rule 115.7b).
    pub fn with_single_target(self) -> TargetFilter {
        self.stack_ability_mut(|t| {
            if let TargetFilter::StackAbility { single_target, .. } = t {
                *single_target = true;
            }
        })
    }
    /// "... with one or more targets".
    pub fn with_targets(self) -> TargetFilter {
        self.stack_ability_mut(|t| {
            if let TargetFilter::StackAbility { with_targets, .. } = t {
                *with_targets = true;
            }
        })
    }
    /// "... that targets [objects] or [a player]" (rule 115.9b).
    pub fn that_targets(
        self,
        objects: Option<ObjectFilter>,
        players: Option<ControllerFilter>,
    ) -> TargetFilter {
        self.stack_ability_mut(|t| {
            if let TargetFilter::StackAbility { targeting, .. } = t {
                *targeting = Some(AbilityTargeting {
                    objects,
                    players,
                    only: false,
                });
            }
        })
    }
}

impl ControllerFilter {
    /// The serde default for fields added after data was written.
    pub fn any() -> ControllerFilter {
        ControllerFilter::Any
    }
}

/// A requirement on objects chosen together (rule 601.2c: of the targets
/// for one instance of the word "target", as a whole; 608.2d: of the
/// objects chosen as an effect resolves): "with total mana value 3 or
/// less", "that share a creature type", "with different names".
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
pub enum Together {
    /// Their total mana value (rule 202.3) is at most this.
    TotalManaValueAtMost(Amount),
    /// Their total mana value (rule 202.3) is at least this; with
    /// `TotalManaValueAtMost` of the same amount, "with total mana value
    /// X" (exactly X).
    TotalManaValueAtLeast(Amount),
    /// Their total power (rule 208.1) is at most this.
    TotalPowerAtMost(Amount),
    /// Their total power (rule 208.1) is at least this.
    TotalPowerAtLeast(Amount),
    /// They share a card type / creature type / color: one that each of
    /// them has (rules 205.2a, 205.3m, 105.1). Fewer than two always do.
    Share(SharedQuality),
    /// No two of them share a card type / creature type / color (rules
    /// 205.2a, 205.3m, 105.1: "two target creatures that share no creature
    /// types"; an object that is every creature type shares one with any
    /// object that has one).
    ShareNo(SharedQuality),
    /// No two of them have the same name (rule 201.2c).
    DifferentNames,
    /// Each matches a different one of these descriptions ("a basic land
    /// card and a Shrine card", rule 701.23h: one search for several
    /// cards): at most one of them per description.
    EachMatchesADifferent(Vec<ObjectFilter>),
    /// "With N or more [color] mana symbols among their mana costs" (rule
    /// 107.4: a hybrid or Phyrexian symbol of that color counts, 107.4e-f).
    ManaSymbolsAtLeast { color: Color, n: u32 },
    /// "With N or more card types among them" (rule 205.2a, as delirium
    /// counts them: an artifact creature card has both types, 207.2c).
    CardTypesAtLeast(u32),
    /// No more than this many of them, the number computed as they're
    /// chosen (rules 107.3, 608.2h: "choose X cards from it", "search that
    /// player's library for that many cards"). With `Effect::ChooseCards`
    /// it caps both bounds: `min: u32::MAX` then means exactly that many,
    /// or all the candidates if there are fewer.
    AtMost(Amount),
    /// No fewer than this many of them, the number computed as they're
    /// chosen (rule 107.1: "exile six cards from your graveyard" is
    /// `AtLeast(6)` with `AtMost(6)`: exactly that many, rule 118.3).
    AtLeast(Amount),
    /// No two of them have the same power (rule 208.1: "with different
    /// powers"), each as it is now; an object with no power has none to
    /// share.
    DifferentPowers,
    /// They all have the same toughness (rule 208.1: "with equal
    /// toughness"), each as it is now. Fewer than two always do.
    EqualToughness,
    /// No two of them have the same mana value (rules 202.3, 601.2c:
    /// "that each have a different mana value"), each as it is now.
    DifferentManaValues,
    /// They all have the same owner (rule 108.3: "two cards from a single
    /// graveyard", each graveyard being its owner's, 404.1).
    SameOwner,
    /// Each has the same name as a different one of the objects matching
    /// this filter (rule 201.2: "for each creature you control, ... a
    /// creature card with the same name as that creature"): a matching of
    /// chosen objects to those objects, which are found as they're chosen
    /// (608.2h).
    EachSharesANameWithADifferent(Box<ObjectFilter>),
    /// "For each card type among [the objects of these events], a card of
    /// that type" (rules 205.2a, 608.2d: "for each card type among
    /// noncreature spells you've cast this turn, ... a card of that type"):
    /// each has one of the card types among the objects of the events
    /// matching the pattern in the window (each as the event recorded it,
    /// as `Amount::CardTypesAmongEvents` counts them), a different one each
    /// (a matching of objects to types: an artifact creature card fills one
    /// type only). The types are found as they're chosen (608.2h).
    OnePerCardTypeAmongEvents {
        event: Box<crate::event::EventFilter>,
        window: crate::event::Window,
    },
}

impl Together {
    /// Rule 608.2b: whether the requirement is part of each target's
    /// legality as the spell or ability resolves, checked again among the
    /// targets still legal ("two target creatures that share no creature
    /// types": once they share one, neither is legal, Rivals' Duel's
    /// ruling; "any number of target creatures with equal toughness":
    /// V.A.T.S.'s; "with total power 10 or less": once they have more, none is,
    /// Reunion of the House's ruling). How many targets were chosen (601.2c)
    /// isn't checked again.
    pub fn rechecked_as_it_resolves(&self) -> bool {
        matches!(
            self,
            Together::Share(_)
                | Together::ShareNo(_)
                | Together::EqualToughness
                | Together::TotalPowerAtMost(_)
                | Together::TotalManaValueAtMost(_)
        )
    }

    /// Whether objects that don't meet the requirement still wouldn't with
    /// more of them, whatever they are: with one chosen, what may be chosen
    /// beside it is what meets it with that one (rule 601.2c).
    pub fn broken_for_good(&self) -> bool {
        matches!(
            self,
            Together::Share(_)
                | Together::ShareNo(_)
                | Together::DifferentNames
                | Together::DifferentPowers
                | Together::DifferentManaValues
                | Together::EqualToughness
                | Together::SameOwner
                | Together::EachMatchesADifferent(_)
                | Together::TotalManaValueAtMost(Amount::Fixed(_))
        )
    }

    /// "With total mana value [amount]": exactly that much (rule 202.3).
    pub fn total_mana_value(amount: Amount) -> Vec<Together> {
        vec![
            Together::TotalManaValueAtLeast(amount.clone()),
            Together::TotalManaValueAtMost(amount),
        ]
    }

    /// Rules 107.3a / 602.2b: a requirement naming X ("with total mana value
    /// X") reads the X announced for the ability.
    pub fn fix_x(&mut self, x: u32) {
        crate::walk::each_amount(self, &mut |a| {
            if *a == Amount::X {
                *a = Amount::Fixed(x as i32);
            }
        });
    }
}

/// A quality objects may share (`Together::Share`, `Predicate::Shares`).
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
pub enum SharedQuality {
    /// A card type (rule 205.2a).
    CardType,
    /// A permanent type (rule 110.4: artifact, battle, creature,
    /// enchantment, land, planeswalker).
    PermanentType,
    /// A creature type (rule 205.3m; an object that is every creature type
    /// shares each one).
    CreatureType,
    /// A color (rule 105.1; colorless isn't a color, 105.2c).
    Color,
    /// A name (rule 201.2: "with the same name as [that card]"; a nameless
    /// object shares no name, 201.2b).
    Name,
    /// A land type (rule 205.3i: the land subtypes, the basic land types
    /// among them).
    LandType,
}

/// One instance of the word "target" on a spell or ability (rule 115.1).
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
#[walk(node = target_spec)]
pub struct TargetSpec {
    pub filter: TargetFilter,
    /// "up to N": this target may be left unchosen (rule 115.6, 601.2c).
    pub optional: bool,
    /// Must be controlled by a different player than the target at this
    /// index ("two target creatures controlled by different players").
    pub different_controller_from: Option<usize>,
    /// Must be controlled by the same player as the target at this index
    /// ("two target creatures controlled by the same player"), as they are
    /// chosen (rule 601.2c) and again as the spell or ability resolves
    /// (608.2b): under different players' control by then, neither is
    /// legal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub same_controller_as: Option<usize>,
    /// "Any number of target ...": this (last) spec may be matched by any
    /// number of targets. Before another spec, only in a triggered ability
    /// that isn't modal: it's as many optional places as there are legal
    /// targets as the ability is put on the stack
    /// (`TargetSpec::open_places`), read with `Objects::TargetsOfInstance`. With `divide_total`, the effect is divided among
    /// them: each entry in the target list is one unit (rule 115.7f /
    /// 601.2d), so a target listed three times gets three.
    pub any_number: bool,
    /// The total divided (rule 601.2d), computed as the targets are chosen:
    /// a number, the X announced for a spell (`Amount::X`, 601.2b), or a
    /// number the text defines ("where X is the number of lands you
    /// control"), for a triggered ability as it's put on the stack
    /// (603.3d). (A plain number, as states saved before it was an
    /// `Amount` have it, still reads as `Fixed`.)
    #[serde(
        default,
        deserialize_with = "crate::effect::option_amount_or_number",
        skip_serializing_if = "Option::is_none"
    )]
    pub divide_total: Option<Amount>,
    /// Rule 601.2d: with `divide_total`, as few as the player likes may be
    /// divided ("distribute up to that many +1/+1 counters among any number
    /// of target creatures"): each target still gets at least one, and the
    /// rest of the total goes nowhere.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub divide_up_to: bool,
    /// This spec is a new instance of the word "target", separate from the
    /// specs before it (rule 115.3): it may choose an object or player
    /// already chosen for those. Consecutive specs without it are one
    /// instance ("two target creatures") and must choose different things.
    #[serde(default)]
    pub separate_word: bool,
    /// Rule 601.2c: a target chosen only if the spell is kicked
    /// (`Some(true)`, "if kicked, ... target ...") or only if it isn't
    /// (`Some(false)`, the text a kicked version replaces).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kicked: Option<bool>,
    /// Rules 702.194c / 601.2c: a target chosen only if the spell is cast
    /// using teamwork (`Some(true)`) or only if it isn't (`Some(false)`,
    /// the text the teamwork version replaces).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teamwork: Option<bool>,
    /// Rule 702.174m: a target chosen only if the spell's gift was promised
    /// (`Some(true)`) or only if it wasn't (`Some(false)`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<bool>,
    /// Rules 601.2c / 702.166d: a target chosen only if the spell's
    /// optional additional cost is paid (`Some(true)`: "if this spell was
    /// bargained, target ..."), or only if it isn't (`Some(false)`).
    /// Written with `if_bargained()` / `unless_bargained()`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optional_cost: Option<bool>,
    /// Rules 702.113a-b / 601.2c: a target chosen only if the spell's
    /// awaken cost was paid (its printed alternative cost,
    /// `AlternativeCost::Printed`): "target land you control". Written
    /// with `if_awakened()` (`CardDefinition::awaken` adds it).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub awaken: bool,
    /// Must be in the same zone as the target at this index ("up to two
    /// target cards from a single graveyard").
    #[serde(default)]
    pub same_zone_as: Option<usize>,
    /// Must be attached to the target at this index ("target Equipment
    /// attached to that creature").
    #[serde(default)]
    pub attached_to_target: Option<usize>,
    /// With `any_number`: no two of the targets it takes are controlled by
    /// the same player ("for each opponent, up to one target creature that
    /// player controls").
    #[serde(default)]
    pub distinct_controllers: bool,
    /// With `any_number`: "up to one target [card] of each card type" (rule
    /// 205.2a): each target it takes stands for a different card type it
    /// has (an artifact creature card may be the artifact or the creature).
    #[serde(default)]
    pub one_per_card_type: bool,
    /// With `any_number`: "up to X target ..." / "up to that many target
    /// ..." (rule 601.2c: the number of targets is defined by the text, or
    /// depends on the X announced, 601.2b): at most this many of them,
    /// computed as the targets are chosen. With `divide_total` it counts
    /// the different targets, not the units ("divided as you choose among
    /// one or two targets", rule 601.2d).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_count: Option<Amount>,
    /// With `max_count`: exactly that many ("exactly X target ...", "X
    /// target ...", rule 601.2c).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exact_count: bool,
    /// Requirements on the targets this instance of the word "target" takes
    /// (this spec and those after it until the next `separate_word`), as a
    /// whole (rule 601.2c): "two target creatures that share a creature
    /// type", "up to three target cards with total mana value 3 or less".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub together: Vec<Together>,
    /// One of a variable number of targets (rule 601.2c: "for each player,
    /// choose target permanent that player controls"): required when it
    /// has a legal choice, left unchosen when it has none, which doesn't
    /// remove a triggered ability (603.3d) or stop a spell being cast.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub if_able: bool,
    /// "Target ... chosen at random" (rules 115.1, 601.2c, 602.2b, 603.3d):
    /// nobody chooses it; the game picks one of its legal targets with
    /// `state.rng` as the spell is cast or the ability is activated or put
    /// on the stack (`targets::pick_random_targets`), and the action names
    /// none. Every spec of the spell or ability is then chosen at random.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub at_random: bool,
    /// Read only from states saved when "X divided" was a flag of its own:
    /// `true` is a `divide_total` of `Amount::X` (`TargetSpec::divided_total`).
    #[serde(default, skip_serializing)]
    #[schemars(skip)]
    pub divide_x: bool,
    /// Rule 115.3, as the text overrides it ("each mode must target a
    /// different player"): this target must be a different object or player
    /// than every other target with this flag, though each is its own word
    /// "target". Written with `TargetSpec::each_different`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub each_different: bool,
    /// Rules 115.3 / 601.2c: "any other target" after "any target": not the
    /// object or player chosen for the target at this index. Written with
    /// `TargetSpec::different_from_target`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub different_from: Option<usize>,
    /// Rule 601.2c: a target chosen only if this condition holds as the
    /// spell is cast ("if you cast this spell during your main phase, ...
    /// up to one other target ..."), judged for its caster with the spell
    /// as "this". Written with `TargetSpec::if_cast`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub if_cast: Option<Box<crate::effect::Condition>>,
    /// "Target creature of an opponent's choice" (rules 601.2c, 602.2b, as
    /// the text overrides who chooses): an opponent of the caster chooses
    /// this target as the spell is cast or the ability activated
    /// (`Decision::ChooseTargetOfOpponentsChoice`); the caster's action
    /// leaves it out of its targets. At most one per spell or ability, a
    /// single target. Written with `TargetSpec::of_an_opponents_choice`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chosen_by_opponent: bool,
    /// "This ability still resolves if its target becomes illegal" (an
    /// exception to rule 608.2b).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub resolves_without: bool,
}

impl TargetFilter {
    /// Whether only objects with this subtype can be chosen.
    fn requires_subtype(&self, subtype: &str) -> bool {
        match self {
            TargetFilter::Object(filter) => filter.requires_subtype(subtype),
            TargetFilter::AnyOf(filters) => filters.iter().all(|f| f.requires_subtype(subtype)),
            TargetFilter::AllOf(filters) => filters.iter().any(|f| f.requires_subtype(subtype)),
            TargetFilter::Player(_)
            | TargetFilter::AnyTarget
            | TargetFilter::PlayerOrPlaneswalker
            | TargetFilter::StackAbility { .. }
            | TargetFilter::PlayerWhere { .. } => false,
        }
    }
}

impl TargetSpec {
    /// Whether only objects with this subtype can be this target.
    pub(crate) fn requires_subtype(&self, subtype: &str) -> bool {
        self.filter.requires_subtype(subtype)
    }
    /// Rules 601.2c / 115.3: the targets of a spell or ability, with "up to
    /// N target ..." (`up_to(Amount::Fixed(N))`) followed by another target
    /// ("Return up to two target creatures ... Target player draws two
    /// cards") written as N places of one instance of the word "target",
    /// each optional (left unchosen with `Target::Unchosen`; with
    /// `exact_count`, each required), all different (115.3); the next spec
    /// starts a new instance of the word (`separate_word`). Only a last
    /// spec may take any number of targets, so the ones after it get their
    /// places: an index (`Objects::Target`, a spec's reference to an
    /// earlier target) counts those N places. A last "up to N", a divided
    /// one and a variable one are kept as they are.
    pub fn places(specs: Vec<TargetSpec>) -> Vec<TargetSpec> {
        let n = specs.len();
        let mut out = Vec::with_capacity(n);
        let mut new_word = false;
        for (i, mut spec) in specs.into_iter().enumerate() {
            if std::mem::take(&mut new_word) {
                spec.separate_word = true;
            }
            let expandable = i + 1 < n
                && spec.any_number
                && spec.divide_total.is_none()
                && !spec.distinct_controllers
                && !spec.one_per_card_type;
            let count = match &spec.max_count {
                Some(Amount::Fixed(k)) if expandable && *k > 0 => *k as usize,
                _ => {
                    out.push(spec);
                    continue;
                }
            };
            let mut place = spec;
            place.any_number = false;
            place.max_count = None;
            place.optional = !std::mem::take(&mut place.exact_count);
            for j in 0..count {
                let mut p = place.clone();
                if j > 0 {
                    p.separate_word = false;
                    p.together = vec![];
                }
                out.push(p);
            }
            new_word = true;
        }
        out
    }

    /// Rules 601.2c / 603.3d: "any number of target ..." before another
    /// target, as the triggered ability is put on the stack: as many places
    /// of that instance of the word "target" as there are legal targets for
    /// it (`legal`), each optional, all different (115.3).
    pub(crate) fn open_places(
        specs: Vec<TargetSpec>,
        legal: impl Fn(&TargetSpec) -> usize,
    ) -> Vec<TargetSpec> {
        let n = specs.len();
        let mut out = Vec::with_capacity(n);
        for (i, spec) in specs.into_iter().enumerate() {
            let open = i + 1 < n && spec.any_number && !spec.is_divided();
            if !open || spec.max_count.is_some() {
                out.push(spec);
                continue;
            }
            // At least one, which starts the instance even when it's empty.
            for j in 0..legal(&spec).max(1) {
                out.push(TargetSpec {
                    any_number: false,
                    optional: true,
                    separate_word: spec.separate_word && j == 0,
                    ..spec.clone()
                });
            }
        }
        out
    }

    /// Rules 700.2d / 601.2c: a mode's target spec as part of the targets
    /// of several chosen modes, its own targets starting `by` places in: its
    /// references to the mode's earlier targets ("target player shuffles up
    /// to three target cards from their graveyard") follow them.
    pub(crate) fn shift_target_indices(&mut self, by: usize) {
        if by == 0 {
            return;
        }
        crate::walk::each_target_index(self, &mut |i| *i += by);
    }

    /// One target of this kind, with no further requirements.
    pub fn with_filter(filter: TargetFilter) -> Self {
        TargetSpec {
            filter,
            optional: false,
            different_controller_from: None,
            same_controller_as: None,
            any_number: false,
            divide_total: None,
            divide_up_to: false,
            separate_word: false,
            kicked: None,
            teamwork: None,
            gift: None,
            optional_cost: None,
            awaken: false,
            same_zone_as: None,
            attached_to_target: None,
            distinct_controllers: false,
            one_per_card_type: false,
            max_count: None,
            exact_count: false,
            together: vec![],
            if_able: false,
            at_random: false,
            divide_x: false,
            each_different: false,
            different_from: None,
            if_cast: None,
            chosen_by_opponent: false,
            resolves_without: false,
        }
    }

    /// "... of an opponent's choice" (rules 601.2c, 602.2b): an opponent
    /// chooses this target.
    pub fn of_an_opponents_choice(mut self) -> Self {
        self.chosen_by_opponent = true;
        self
    }

    /// Chosen only if `condition` holds as the spell is cast (rule
    /// 601.2c): "if you cast this spell during your main phase".
    pub fn if_cast(mut self, condition: crate::effect::Condition) -> Self {
        self.if_cast = Some(Box::new(condition));
        self
    }

    /// Whether this target is chosen for the spell `card` `player` casts
    /// (its `if_cast` condition, rule 601.2c).
    pub fn chosen_as_cast(
        &self,
        s: &crate::state::GameState,
        player: crate::ids::PlayerId,
        card: crate::ids::ObjectId,
    ) -> bool {
        self.if_cast.as_ref().is_none_or(|c| {
            crate::engine::resolve::condition_holds(s, c, player, Some(card), false)
        })
    }

    /// "[Any] other target" (rules 115.3, 601.2c): not the object or player
    /// chosen for the target at `index`.
    pub fn different_from_target(mut self, index: usize) -> Self {
        self.different_from = Some(index);
        self
    }

    /// "Each [mode] must target a different [player]" (rule 115.3, as the
    /// text says): no other target with this flag may be the same.
    pub fn each_different(mut self) -> Self {
        self.each_different = true;
        self
    }
    pub fn object(filter: ObjectFilter) -> Self {
        Self::with_filter(TargetFilter::Object(filter))
    }
    pub fn creature() -> Self {
        Self::object(ObjectFilter::creature())
    }
    pub fn permanent() -> Self {
        Self::object(ObjectFilter::permanent())
    }
    /// "Target permanent or player".
    pub fn permanent_or_player() -> Self {
        Self::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::permanent()),
            TargetFilter::Player(ControllerFilter::Any),
        ]))
    }
    pub fn creature_or_planeswalker() -> Self {
        Self::object(ObjectFilter::creature().with_type(CardType::Planeswalker))
    }
    pub fn spell() -> Self {
        Self::object(ObjectFilter::spell())
    }
    pub fn creature_spell() -> Self {
        Self::object(ObjectFilter::spell().with_type(CardType::Creature))
    }
    pub fn noncreature_spell() -> Self {
        Self::object(ObjectFilter::spell().not_type(CardType::Creature))
    }
    pub fn player() -> Self {
        Self::with_filter(TargetFilter::Player(ControllerFilter::Any))
    }
    /// "Target player who [condition]" (rule 115.1): the condition judged
    /// for that player (`PlayerRef::ThatPlayer`).
    pub fn player_who(condition: crate::effect::Condition) -> Self {
        Self::with_filter(TargetFilter::PlayerWhere {
            who: ControllerFilter::Any,
            condition: Box::new(condition),
            only_as_chosen: false,
        })
    }
    /// "Choose target opponent who [condition] as you activate this
    /// ability" (rules 601.2c, 602.2b): the condition, judged for that
    /// player (`PlayerRef::ThatPlayer`), isn't checked again on resolution.
    pub fn opponent_who_as_chosen(condition: crate::effect::Condition) -> Self {
        Self::with_filter(TargetFilter::PlayerWhere {
            who: ControllerFilter::Opponent,
            condition: Box::new(condition),
            only_as_chosen: true,
        })
    }
    pub fn opponent() -> Self {
        Self::with_filter(TargetFilter::Player(ControllerFilter::Opponent))
    }
    pub fn any_target() -> Self {
        Self::with_filter(TargetFilter::AnyTarget)
    }
    /// "Any other target" / "another target" (rule 115.4): a creature,
    /// player, planeswalker or battle other than the objects matching
    /// `other_than` ("enchanted creature deals damage to any other
    /// target").
    pub fn any_other_target(other_than: ObjectFilter) -> Self {
        Self::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Player(ControllerFilter::Any),
            TargetFilter::Object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Creature, CardType::Planeswalker, CardType::Battle])
                    .except(other_than),
            ),
        ]))
    }
    pub fn player_or_planeswalker() -> Self {
        Self::with_filter(TargetFilter::PlayerOrPlaneswalker)
    }
    /// Chosen only if the spell is kicked (rule 601.2c).
    pub fn if_kicked(mut self) -> Self {
        self.kicked = Some(true);
        self
    }
    /// Chosen only if the spell isn't kicked (the kicked text replaces it).
    pub fn unless_kicked(mut self) -> Self {
        self.kicked = Some(false);
        self
    }
    /// Chosen only if the spell's awaken cost was paid (rules 702.113a-b).
    pub fn if_awakened(mut self) -> Self {
        self.awaken = true;
        self
    }
    /// Chosen only if the spell is cast using teamwork (rule 702.194c).
    pub fn if_teamwork(mut self) -> Self {
        self.teamwork = Some(true);
        self
    }
    /// Chosen only if the spell isn't cast using teamwork (the teamwork
    /// text replaces it, rule 702.194c).
    pub fn unless_teamwork(mut self) -> Self {
        self.teamwork = Some(false);
        self
    }
    /// Chosen only if the spell's gift was promised (rule 702.174m).
    pub fn if_gift_promised(mut self) -> Self {
        self.gift = Some(true);
        self
    }
    /// Chosen only if the spell's gift wasn't promised: the target an "if
    /// the gift was promised, instead [other targets]" text replaces (rule
    /// 702.174m).
    pub fn unless_gift_promised(mut self) -> Self {
        self.gift = Some(false);
        self
    }
    /// "Target [triggered] ability you control" (on the stack).
    pub fn own_stack_ability(triggered_only: bool) -> Self {
        Self::with_filter(TargetFilter::StackAbility {
            controller: ControllerFilter::You,
            triggered_only,
            activated_only: false,
            loyalty_only: false,
            source: None,
            single_target: false,
            with_targets: false,
            targeting: None,
        })
    }
    /// "Target activated or triggered ability" (an ability on the stack).
    pub fn stack_ability() -> Self {
        Self::with_filter(TargetFilter::StackAbility {
            controller: ControllerFilter::Any,
            triggered_only: false,
            activated_only: false,
            loyalty_only: false,
            source: None,
            single_target: false,
            with_targets: false,
            targeting: None,
        })
    }
    /// "Target spell or ability that targets [objects] or [a player]"
    /// (rule 115.9b): "counter target spell or ability that targets you or
    /// a creature you control".
    pub fn spell_or_ability_that_targets(
        objects: Option<ObjectFilter>,
        players: Option<ControllerFilter>,
    ) -> Self {
        let mut spell = vec![];
        if let Some(f) = &objects {
            spell.push(ObjectFilter::spell().targeting(f.clone()));
        }
        if let Some(c) = players {
            spell.push(ObjectFilter::spell().targeting_player(c));
        }
        Self::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::spell().any_of(spell)),
            TargetFilter::stack_ability(ControllerFilter::Any).that_targets(objects, players),
        ]))
    }
    /// "Target spell or ability that targets only [this creature]" (rules
    /// 115.1, 115.9c): the one object it targets matches.
    pub fn spell_or_ability_that_targets_only(object: ObjectFilter) -> Self {
        let mut ability = TargetFilter::stack_ability(ControllerFilter::Any)
            .that_targets(Some(object.clone()), None);
        if let TargetFilter::StackAbility {
            targeting: Some(t), ..
        } = &mut ability
        {
            t.only = true;
        }
        Self::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::spell().targets_only(object)),
            ability,
        ]))
    }
    /// "Target spell or ability that targets only a single permanent or
    /// player" (rule 115.9c), however many of its targets that is.
    pub fn spell_or_ability_that_targets_only_one() -> Self {
        let mut ability = TargetFilter::stack_ability(ControllerFilter::Any)
            .that_targets(Some(ObjectFilter::permanent()), Some(ControllerFilter::Any));
        if let TargetFilter::StackAbility {
            targeting: Some(t), ..
        } = &mut ability
        {
            t.only = true;
        }
        Self::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::spell().single_target()),
            ability,
        ]))
    }
    /// "Target spell or ability with a single target" (rule 115.7b).
    pub fn spell_or_ability_with_single_target() -> Self {
        Self::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::spell().with_single_target()),
            TargetFilter::StackAbility {
                controller: ControllerFilter::Any,
                triggered_only: false,
                activated_only: false,
                loyalty_only: false,
                source: None,
                single_target: true,
                with_targets: false,
                targeting: None,
            },
        ]))
    }
    /// "Target spell or ability with one or more targets".
    pub fn spell_or_ability_with_targets() -> Self {
        Self::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Object(ObjectFilter::spell().with_targets()),
            TargetFilter::stack_ability(ControllerFilter::Any).with_targets(),
        ]))
    }
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }
    /// Chosen if there's a legal choice, else left unchosen (`if_able`).
    pub fn if_able(mut self) -> Self {
        self.if_able = true;
        self
    }
    /// "... chosen at random" (rule 115.1: the game picks the target).
    pub fn at_random(mut self) -> Self {
        self.at_random = true;
        self
    }
    /// Whether this spec must be chosen now: not "up to", and not an
    /// `if_able` one with no legal choice (`has_choice`).
    pub(crate) fn required(&self, has_choice: impl FnOnce() -> bool) -> bool {
        !self.optional && (!self.if_able || has_choice())
    }
    /// "For each opponent, up to one target [filter] that player controls":
    /// any number of targets, each controlled by a different player.
    pub fn one_per_controller(mut self) -> Self {
        self.distinct_controllers = true;
        self.any_number()
    }
    /// "Up to one target [card] of each card type" (rule 205.2a).
    pub fn one_per_card_type(mut self) -> Self {
        self.one_per_card_type = true;
        self.any_number()
    }
    /// "Any number of target ..." (rule 601.2c: a variable number of
    /// targets): this last spec may be matched by any number of different
    /// targets, none included.
    pub fn any_number(mut self) -> Self {
        self.any_number = true;
        self.optional = true;
        self
    }
    /// Rules 601.2c-d / 115.7f: this spec, of something on the stack that has
    /// `count` targets for it (and, divided among them, `units`): both were
    /// settled as they were chosen, so new ones are just as many.
    pub(crate) fn settled(mut self, count: usize, units: usize) -> Self {
        self.optional = count == 0;
        self.if_able = false;
        if self.any_number || count == 0 {
            self.max_count = Some(Amount::Fixed(count as i32));
            self.exact_count = true;
        }
        if self.is_divided() {
            self.divide_total = Some(Amount::Fixed(units as i32));
            self.divide_up_to = false;
        }
        self
    }
    /// "Up to X target ..." (rule 601.2c): any number, at most X.
    pub fn up_to_x(self) -> Self {
        self.up_to(Amount::X)
    }
    /// "Up to [amount] target ..." ("up to that many target creatures",
    /// rule 601.2c): any number, at most the amount, computed as the
    /// targets are chosen.
    pub fn up_to(mut self, amount: Amount) -> Self {
        self.any_number = true;
        self.optional = true;
        self.max_count = Some(amount);
        self
    }
    /// "Exactly [amount] target ..." / "X target ..." (rule 601.2c).
    pub fn exactly(mut self, amount: Amount) -> Self {
        self.exact_count = true;
        self.up_to(amount)
    }
    /// A requirement on the targets of this instance of "target" as a whole
    /// (rule 601.2c).
    pub fn together(mut self, requirement: Together) -> Self {
        self.together.push(requirement);
        self
    }
    /// "Divided as you choose among any number of target ...": `total` units.
    pub fn divided(self, total: u32) -> Self {
        self.divided_amount(Amount::Fixed(total as i32))
    }
    /// "X [damage] divided as you choose among any number of targets"
    /// (rule 601.2d), X announced for the spell (601.2b).
    pub fn divided_x(self) -> Self {
        self.divided_amount(Amount::X)
    }
    /// "X [damage] divided as you choose among any number of targets,
    /// where X is [amount]" (rule 601.2d): the total computed as the
    /// targets are chosen (for a triggered ability, as it's put on the
    /// stack, 603.3d). "Any number" includes zero (rules 107.1c, 115.6;
    /// Fireball's ruling: "You may cast Fireball with zero targets,
    /// regardless of the value chosen for X"): with none chosen nothing is
    /// divided; with any chosen, every unit goes to one of them
    /// (`check_target_set`). "Among one, two, or three targets" needs one:
    /// `divided_among_at_most`.
    pub fn divided_amount(mut self, total: Amount) -> Self {
        self.divide_total = Some(total);
        self.any_number()
    }
    /// "Distribute up to [total] counters among any number of target
    /// creatures" (rule 601.2d): as `divided_amount`, but any number of the
    /// units may be left out.
    pub fn divided_up_to_amount(self, total: Amount) -> Self {
        let mut spec = self.divided_amount(total);
        spec.divide_up_to = true;
        spec
    }
    /// The total divided among the targets (rule 601.2d), if the effect is
    /// divided.
    pub fn divided_total(&self) -> Option<Amount> {
        self.divide_total
            .clone()
            .or_else(|| self.divide_x.then_some(Amount::X))
    }
    /// Whether the effect is divided among the targets (rule 601.2d).
    pub fn is_divided(&self) -> bool {
        self.divide_total.is_some() || self.divide_x
    }
    /// "`total` damage divided as you choose among one or two targets"
    /// (rule 601.2d): `total` units among at least one and at most `n`
    /// different targets.
    pub fn divided_among_at_most(self, total: impl Into<Amount>, n: u32) -> Self {
        let mut spec = self
            .divided_amount(total.into())
            .up_to(Amount::Fixed(n as i32));
        spec.optional = false;
        spec
    }
    /// "Distribute `total` counters among up to `n` target creatures"
    /// (rules 115.6, 601.2c-d): none may be chosen, and then nothing is
    /// divided; otherwise every unit goes to one of at most `n` targets.
    pub fn divided_among_up_to(self, total: u32, n: u32) -> Self {
        self.divided(total).up_to(Amount::Fixed(n as i32))
    }
    /// A new instance of the word "target" (rule 115.3), which may repeat
    /// an earlier spec's choice.
    pub fn separate_word(mut self) -> Self {
        self.separate_word = true;
        self
    }
    pub fn different_controller_from(mut self, index: usize) -> Self {
        self.different_controller_from = Some(index);
        self
    }
    /// Whether it must stand in some relation to another target ("controlled
    /// by the same player", "from a single graveyard").
    pub(crate) fn related_to_another(&self) -> bool {
        [
            self.different_controller_from,
            self.same_controller_as,
            self.same_zone_as,
            self.attached_to_target,
            self.different_from,
        ]
        .iter()
        .any(Option::is_some)
    }
    /// "Controlled by the same player" as the target at `index`.
    pub fn same_controller_as(mut self, index: usize) -> Self {
        self.same_controller_as = Some(index);
        self
    }
    /// "This ability still resolves if its target becomes illegal" (an
    /// exception to rule 608.2b).
    pub fn resolves_without(mut self) -> Self {
        self.resolves_without = true;
        self
    }

    /// "From a single graveyard": in the same zone as the target at `index`.
    pub fn same_zone_as(mut self, index: usize) -> Self {
        self.same_zone_as = Some(index);
        self
    }
    /// "Attached to that creature": attached to the target at `index`.
    pub fn attached_to_target(mut self, index: usize) -> Self {
        self.attached_to_target = Some(index);
        self
    }
    fn map_object(mut self, f: impl FnOnce(ObjectFilter) -> ObjectFilter) -> Self {
        if let TargetFilter::Object(filter) = self.filter {
            self.filter = TargetFilter::Object(f(filter));
        }
        self
    }
    pub fn you_control(self) -> Self {
        self.map_object(ObjectFilter::you_control)
    }
    pub fn opponent_controls(self) -> Self {
        self.map_object(ObjectFilter::opponent_controls)
    }
    pub fn other(self) -> Self {
        self.map_object(ObjectFilter::other)
    }
}

/// A chosen target. Spells on the stack are objects, so `Object` covers them.
/// Abilities on the stack cannot be targeted yet.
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
pub enum Target {
    Object(ObjectId),
    Player(PlayerId),
    /// Rule 601.2c: an optional ("up to one") target left unchosen, holding
    /// its spec's place so the targets after it fill the specs after it
    /// (Dissection Practice: no creature for the +1/+1, one for the
    /// -1/-1). Only needed before a chosen target: optional specs at the
    /// end are simply left out, and the engine drops trailing `Unchosen`s.
    /// It never refers to anything, so it's never a legal target.
    Unchosen,
}

/// A `Target`, or a bare object id as a field that once held only an
/// object has it in older saves.
pub(crate) fn target_or_object<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Target, D::Error> {
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum TargetOrObject {
        Target(Target),
        Object(ObjectId),
    }
    Ok(
        match <TargetOrObject as serde::Deserialize>::deserialize(d)? {
            TargetOrObject::Target(t) => t,
            TargetOrObject::Object(id) => Target::Object(id),
        },
    )
}
