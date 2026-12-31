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

use crate::ability::Keyword;
use crate::card::{CardDefinition, CardType};
use crate::event::{EventFilter, EventKind, EventPredicate, Window};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaCost, ManaType};
use crate::name::Name;
use crate::object::CounterKind;
use crate::target::{FilterZone, ObjectFilter, Predicate, SourceRelation};
use crate::walk::{self, Walk};
use serde::{Deserialize, Serialize};

/// A number in an effect (rule 608.2h: determined as the effect applies).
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
#[walk(node = amount)]
pub enum Amount {
    Fixed(i32),
    /// The value chosen for X when casting or activating (rule 107.3).
    X,
    /// The amount carried by the triggering event (damage dealt, life
    /// gained).
    EventAmount,
    /// A quantity of the first object `of` denotes, as it is now or as it
    /// last existed (rule 608.2h): "its power", "the number of counters on
    /// this creature".
    Quantity {
        of: Objects,
        what: Quantity,
    },
    /// A number summarizing the objects `over` denotes: "the number of
    /// creatures you control", "the greatest power among ...".
    Aggregate {
        over: Objects,
        #[serde(deserialize_with = "aggregate_or_saved")]
        what: Aggregate,
    },
    /// A player's life total.
    LifeOf(PlayerRef),
    /// The amount of unspent mana in a player's mana pool ("as long as you
    /// have six or more unspent mana", rule 106.4).
    UnspentManaOf(PlayerRef),
    /// The amount of unspent mana of one type in a player's mana pool
    /// ("for each unspent green mana you have", rule 106.4).
    UnspentManaOfType(PlayerRef, crate::mana::ManaType),
    /// "The life paid as this entered" (rule 607.2g).
    LifePaidAsEntered,
    /// "The last chosen number" (rule 607.2d): the number the source chose
    /// most recently (as it entered, `EnterChoiceKind::Number`, or as its
    /// ability resolved, `Effect::ChooseNumber`); 0 if none was.
    ChosenNumber,
    /// "The number they guessed" (rule 608.2d; `NumberGuess`).
    GuessedNumber,
    /// "The greatest number noted for it this turn": of the mana values the
    /// source noted (`StaticAbility::NotesManaValuesOfExiledCards`); 0 if
    /// none this turn, or it's not on the battlefield.
    GreatestNotedThisTurn,
    /// Rule 103.4: the starting life total.
    StartingLife,
    /// Rules 700.1 / 603.10: how many events matching the pattern happened
    /// in the window ("the number of cards you've drawn this turn", "for
    /// each creature that died this turn"); an event about several objects
    /// counts each one the pattern's object filter matches.
    CountEvents {
        event: EventFilter,
        window: Window,
    },
    /// How many different amounts the events matching the pattern in the
    /// window had ("for each different result" of the dice rolled, rule
    /// 706.4: `Amount::different_results`).
    DifferentAmounts {
        event: EventFilter,
        window: Window,
    },
    /// The total amount of the events matching the pattern in the window
    /// ("the amount of life you gained this turn").
    SumEvents {
        event: EventFilter,
        window: Window,
    },
    /// "That excess damage", all of it (rules 120.4b, 120.10): the total
    /// excess damage of the damage events matching the pattern in the window
    /// ("if that creature was dealt excess damage this turn, you get X {E},
    /// where X is that excess damage").
    SumExcessDamage {
        event: crate::event::EventFilter,
        window: crate::event::Window,
    },
    /// The number of different dungeons the controller has completed this
    /// game (rule 309.7).
    DifferentDungeonsCompleted,
    /// The total power of the attackers of the attacks (`EventKind::Attacked`)
    /// matching the pattern in the window, each as it was declared (rules
    /// 508.1, 207.2c pack tactics: "if you attacked with creatures with
    /// total power 6 or greater this combat"; `Condition::attacked_with_total_power`).
    AttackersTotalPower {
        event: EventFilter,
        window: Window,
    },
    /// Rules 205.2a / 700.1: the number of card types among the objects of
    /// the events matching the pattern in the window, each as the event
    /// recorded it ("each card type among spells you've cast this turn": a
    /// spell as it was cast, 601.2i, even once it has resolved and is a new
    /// object, 400.7); an artifact creature counts both.
    CardTypesAmongEvents {
        event: EventFilter,
        window: Window,
    },
    /// Rules 700.1 / 400.7: the number of different objects playing `role`
    /// in the events matching the pattern in the window ("three or more
    /// sources you controlled dealt damage this turn": each source once,
    /// however often it dealt damage; "three or more creatures attacked
    /// this turn": each attacker once). An object that changed zones is a
    /// new object (400.7).
    CountDistinct {
        event: EventFilter,
        window: Window,
        role: crate::target::EventRole,
    },
    /// "The greatest amount of damage dealt by a source to a permanent or
    /// player this turn" (rules 120.1, 700.1): the most that any one source
    /// dealt any one recipient in the window, all the damage that source
    /// dealt it added up; 0 if no damage was dealt. An object that changed
    /// zones is a new source or recipient (400.7).
    GreatestDamageBySourceToRecipient {
        window: Window,
    },
    /// Rules 700.1 / 400.7: of the objects playing `role` in the events
    /// matching the pattern in the window, the greatest total amount of one
    /// object's events ("a source you controlled dealt 5 or more damage this
    /// turn": each source's damage added up, however often and to whomever
    /// it was dealt); 0 if there were none. An object that changed zones is
    /// a new object (400.7).
    GreatestSumOfOne {
        event: EventFilter,
        window: Window,
        role: crate::target::EventRole,
    },
    /// How many times the resolving ability has resolved this turn.
    ThisAbilityResolutionsThisTurn,
    /// Rules 602.2b / 106.3: of the mana spent to activate the resolving
    /// ability ("if mana from a Treasure was spent to activate this
    /// ability", "if exactly three colors of mana were spent to activate
    /// this ability"); 0 for a triggered ability or a copy (707.10: a copy
    /// isn't activated).
    ManaSpentToActivate(ManaSpent),
    /// Rules 602.2b / 119.4: the life paid to activate the ability this
    /// trigger is about ("whenever you activate an ability, if life was paid
    /// to activate it, you may pay that much life again":
    /// `EventPredicate::LifePaidToActivate`).
    LifePaidToActivate,
    /// Excess damage from the last damage instruction (rule 120.4b).
    LastExcessDamage,
    /// "That many", "that much": what the instruction of that name
    /// (`Effect::named`) did, as a number: the objects it moved, created or
    /// chose, the cards it drew, the damage it dealt, ...; 0 if it wasn't
    /// followed.
    Called(Name),
    /// "The excess damage" dealt by the instruction of that name (rule
    /// 120.4b).
    ExcessNamed(Name),
    /// The excess damage in the event a triggered ability triggered on
    /// ("deals damage equal to the excess", rules 120.10, 603.2):
    /// `GameEvent::DamageDealt::excess_amount`.
    EventExcessDamage,
    /// Of the mana the event a triggered ability triggered on spent (rules
    /// 603.2, 702.24a: "whenever this creature's cumulative upkeep is
    /// paid, it gets +1/+0 ... for each {B} or {R} spent this way"); 0
    /// for an event that spent none.
    EventManaSpent(ManaSpent),
    /// What the previous instruction did, as a number: permanents
    /// destroyed or sacrificed, cards exiled or milled, total life lost or
    /// gained. A register, for the engine and games saved before results
    /// had names: a card writes `Amount::named`.
    LastCount,
    /// How many times the current object was listed as a target (divided
    /// effects, rule 601.2d).
    Listings,
    /// Rule 601.2c: the number of targets chosen for the spell or ability
    /// ("any number of targets"; "for each target beyond the first"), each
    /// object or player counted once however many instances of "target"
    /// chose it. In a cost change of spells being cast
    /// (`StaticAbility::CostReductionBy` / `CostIncreaseBy`), the targets
    /// of the spell being cast ("cost {1} less for each target", 601.2f).
    /// As the spell or ability resolves, only the targets still legal
    /// (608.2b: "divided evenly among any number of targets").
    TargetsChosen,
    /// `of / by`, rounded as the card says (rule 107.1a: "divided evenly,
    /// rounded down"); 0 when `by` is 0 or less.
    Quotient {
        of: Box<Amount>,
        by: Box<Amount>,
        round_up: bool,
    },
    /// `amount * factor` ("2 life for each Gate").
    Scaled(Box<Amount>, i32),
    /// The product of two amounts ("X life for each creature you chose",
    /// rule 107.1).
    Product(Box<Amount>, Box<Amount>),
    /// Two to the power of the amount ("2ˣ"; rule 107.1: an integer; a
    /// negative exponent counts as 0). Capped at 2^16, far more than any
    /// game has cards for.
    TwoToThePowerOf(Box<Amount>),
    /// "Half [amount], rounded up / down" (rule 107.1a: a fraction is
    /// rounded the way the card says).
    Half {
        of: Box<Amount>,
        round_up: bool,
    },
    /// `amount + n` (n may be negative: "one fewer").
    Plus(Box<Amount>, i32),
    /// `a - b`.
    Minus(Box<Amount>, Box<Amount>),
    /// The smallest of these amounts (rule 107.1: a number; "X damage, but
    /// not more than the creature's toughness", "but not more life than
    /// the player's life total"); 0 for none.
    Min(Vec<Amount>),
    /// The controller's devotion to these colors (rule 700.5), with the
    /// effects that modify devotion (700.5a, `StaticAbility::DevotionModifier`).
    Devotion(Vec<crate::mana::Color>),
    /// How many times the controller has cycled a card with this name this
    /// game (rules 702.29a, 201.2: "a card named [name]").
    TimesCycledThisGame(String),
    /// "For each 1 damage prevented this way" (rules 615.5, 615.12): the
    /// damage a static prevention ability's additional effect follows from
    /// that it actually prevented; 0 for damage that can't be prevented
    /// (where "that many", `EventAmount`, is still the damage).
    PreventedThisWay,
    /// The controller's devotion to the color of the mana chosen for this
    /// ability (rules 700.5, 106.1a: "choose a color. Add an amount of mana
    /// of that color equal to your devotion to that color";
    /// `ManaSource::mana_choice`); 0 with no color chosen.
    DevotionToChosenColor,
    /// `amount / divisor`, rounded as the card says (rule 107.1a): "+2/+0
    /// for every seven cards" is `Scaled(DividedBy { .., 7, false }, 2)`.
    DividedBy {
        of: Box<Amount>,
        divisor: i32,
        round_up: bool,
    },
    /// `then` if the condition holds, otherwise `otherwise` ("this ability
    /// costs {2} less to activate if you control ...", rules 602.2b /
    /// 118.7a: the condition is checked as the total cost is determined,
    /// with the chosen targets).
    IfElse {
        condition: Box<Condition>,
        then: Box<Amount>,
        otherwise: Box<Amount>,
    },
    /// "For each graveyard with seven or more cards in it": how many of the
    /// players `players` denotes the condition holds for, with
    /// `PlayerRef::ThatPlayer` / `ControllerFilter::ThatPlayer` bound to
    /// each (rule 404.1: each player has their own graveyard).
    CountPlayers {
        players: PlayerRef,
        condition: Box<Condition>,
    },
    /// "The greatest number of cards a player discarded this way": the
    /// greatest value of `amount` for the players `players` denotes, with
    /// `PlayerRef::ThatPlayer` / `ControllerFilter::ThatPlayer` bound to
    /// each (rule 608.2h); 0 for none.
    GreatestForPlayers {
        players: PlayerRef,
        amount: Box<Amount>,
    },
    /// How many turns the player has taken this game, the current one
    /// included (rule 500.1: a turn; 500.7: extra turns are turns taken).
    TurnsTaken(PlayerRef),
    /// The number of cards that player had in hand as this turn began (rule
    /// 500.1).
    HandAsTurnBegan(PlayerRef),
    /// How many spells the player has cast this game (rule 601.2i: a spell
    /// being cast isn't counted until it becomes cast): "if this spell is
    /// the first spell you've cast this game" is this being 0 while it's
    /// cast.
    SpellsCastThisGame(PlayerRef),
    /// How many cards were in the first of these players' starting deck
    /// (rule 103.2a; `Player::starting_deck_size`).
    StartingDeckSize(PlayerRef),
    /// The player's speed (rule 702.179); 702.179f: 0 if they have none.
    Speed(PlayerRef),
    /// How many times the Ring has tempted the player this game (rule
    /// 701.54c).
    RingTempted(PlayerRef),
    /// The votes something got (rule 701.38, `Amount::votes`).
    Votes(crate::mechanics::vote::VotesFor),
    /// The number of counters of a kind the player has (rule 122.1):
    /// poison counters (122.1f; corrupted's "if an opponent has three or
    /// more poison counters", `Amount::poison_counters`), energy counters
    /// (107.14, `Amount::energy`). Saved as `PoisonCounters` with the
    /// player alone before other kinds were kept, it loads as poison.
    #[serde(
        alias = "PoisonCounters",
        deserialize_with = "player_counters_or_poison"
    )]
    PlayerCounters(PlayerRef, CounterKind),
    /// The number of counters the player has, of every kind together (rule
    /// 122.1): poison, energy, experience, rad and any other. For several
    /// players (`PlayerRef::EachPlayer`: "for each counter among players"),
    /// theirs added up.
    PlayerCountersOfAllKinds(PlayerRef),
    /// "[Amount] as you cast this spell" (rule 601.2i): the amount is
    /// determined as the spell becomes cast (for its caster, with the card
    /// as "this") and the number kept on the spell; as it resolves, it is
    /// that number (608.2h: not determined again). 0 for a spell that
    /// wasn't cast (a copy, 707.10).
    WhenCast(Box<Amount>),
}

/// A measure of the mana spent on a cost (rules 601.2h, 602.2b: the mana
/// that paid it).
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
pub enum ManaSpent {
    /// How much mana.
    Total,
    /// The number of colors among it (rules 105.1, 105.2c: colorless mana
    /// has no color).
    Colors,
    /// How much of it was of this type.
    OfType(crate::mana::ManaType),
    /// How much of it was of any of these types ("{B} or {R}").
    OfTypes(Vec<crate::mana::ManaType>),
    /// How much of it came from sources matching the filter (rule 106.3),
    /// each judged as it was when the mana was spent (a sacrificed Treasure
    /// as it last existed, 608.2h).
    FromSources(crate::target::ObjectFilter),
}

/// A quantity of one object (`Amount::Quantity`).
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
pub enum Quantity {
    Power,
    Toughness,
    /// Its base power (rule 208.4b: after characteristic-defining
    /// abilities and effects that set power, ignoring effects and counters
    /// that only modify it), as it is now or last existed on the battlefield
    /// (608.2h); 0 for a noncreature.
    BasePower,
    /// Its base toughness (rule 208.4b), like `BasePower`.
    BaseToughness,
    ManaValue,
    /// "That card's mana value", of a card put onto the battlefield (rules
    /// 202.3 / 400.7): the card's own, as it was before it entered, not that
    /// of what it entered as a copy of.
    CardManaValue,
    /// The number of colors it is.
    ColorCount,
    Counters(CounterKind),
    /// "The amount of mana spent to cast it" (rule 601.2h: the mana that
    /// paid the spell's total cost): of a spell, or of the permanent it
    /// became (400.7d); 0 for anything that wasn't cast, or a copy (707.10).
    ManaSpentToCast,
    /// "The number of colors of mana spent to cast it" (rules 601.2h,
    /// 105.1: white, blue, black, red and green; colorless mana has no
    /// color, 105.2c), as converge counts.
    ColorsOfManaSpentToCast,
    /// How much mana of this type was spent to cast it (rule 601.2h: the
    /// mana that paid its total cost): "if {W}{W} was spent to cast it" is
    /// at least 2 of white; of a spell, or of the permanent it became
    /// (400.7d).
    ManaOfTypeSpentToCast(crate::mana::ManaType),
    /// "The amount of {B} spent on X" (rules 107.3, 601.2h): how much mana
    /// of this type was spent on the X of a cost that says what may be spent
    /// on it (`Ability::SpendOnlyColorOnX`), of a spell, or of the permanent
    /// it became (400.7d); 0 for a copy (707.10).
    ManaOfTypeSpentOnX(crate::mana::ManaType),
    /// How much mana from sources matching the filter was spent to cast it
    /// (rules 601.2h, 106.3): "if mana from a Treasure was spent to cast
    /// it" is at least 1; each source judged as it was when the mana was
    /// spent (a sacrificed Treasure as it last existed, 608.2h).
    ManaFromSourcesSpentToCast(ObjectFilter),
    /// "The amount of {S} spent to cast it" (rule 107.4h: mana produced by
    /// snow sources, judged as it was produced); "if {S} was spent" is at
    /// least 1. Of a spell, or of the permanent it became (400.7d).
    SnowManaSpentToCast,
    /// "If {S} of any of that spell's colors was spent to cast it" (rules
    /// 107.4h, 105.1): the snow mana spent of one of its colors.
    SnowManaOfItsColorsSpentToCast,
    /// The value chosen for X as it was cast (rule 107.3), "the value of X"
    /// of a spell, or of the permanent it became (107.3m).
    ValueOfX,
    /// Rule 700.2d: "the number of times you chose a mode for that spell"
    /// (a mode chosen more than once counts each time): of a spell on the
    /// stack; 0 for one that isn't modal.
    ModesChosen,
    /// How many spells were cast this turn before this spell was (rule
    /// 702.40a, storm: "each other spell that was cast before it this
    /// turn"), by any player; 0 for an object that wasn't cast. As storm
    /// was saved before `Amount::spells_cast_this_turn_before`, which it is
    /// now built with; still loads, and counts the same.
    SpellsCastBeforeItThisTurn,
    /// How many spells its caster had cast this game before it ("if this
    /// spell is the first spell you've cast this game"); 0 for one that
    /// wasn't cast.
    SpellsItsCasterCastBeforeItThisGame,
    /// The number of counters on it, of all kinds together (rule 122.1:
    /// "that many" for "a creature with one or more counters on it").
    TotalCounters,
    /// Its level (rule 717.2b: a designation any permanent can have;
    /// 717.2d: 1 if it has none).
    Level,
    /// The number of mana symbols of this color in its mana cost (rules
    /// 107.4, 202.1): a hybrid symbol with that color counts (107.4e), as
    /// does a Phyrexian one (107.4f) — "one or more blue mana symbols in its
    /// mana cost ... that many".
    ManaSymbols(crate::mana::Color),
    /// Rules 702.184a / 702.184c: the number of charge counters it
    /// stations permanents with: its power, or its toughness while a
    /// static ability says it stations using toughness, plus any bonus a
    /// static ability gives (`StaticAbility::CountsForTapCosts`).
    StationAmount,
    /// The number of its creature types (rule 205.3m: one that is every
    /// creature type has each of them).
    CreatureTypes,
    /// How many supertypes, card types and subtypes it has (rules 205.2a,
    /// 205.3a, 205.4a), as it is now or last existed.
    SupertypesTypesAndSubtypes,
    /// "The number of creature types noted for it" (rule 607.2e;
    /// `Effect::NoteCreatureType`, `Effect::NoteCreatureTypeOf`).
    NotedCreatureTypes,
    /// "The greatest number of stored results on it of the same value" (rule
    /// 706.8a; `Effect::storing_results`).
    MostStoredResultsAlike,
    /// Rule 404.2: the number of cards matching the filter above it in its
    /// graveyard (put there after it: "with three or more creature cards
    /// above it"); 0 for an object not in a graveyard.
    CardsAboveIt(ObjectFilter),
    /// Rule 404.2: the number of cards matching the filter below it in its
    /// graveyard; 0 for an object not in a graveyard. A new quantity that
    /// reads a card's place in a graveyard is added to
    /// `CardTable::reads_graveyard_order` (404.3).
    CardsBelowIt(ObjectFilter),
    /// Rule 701.20a: the number of cards above it in its library ("until an
    /// artifact card or X cards are revealed, whichever comes first": the
    /// card with X - 1 above it stops `Effect::RevealUntil`); 0 for an
    /// object not in a library.
    CardsAboveItInLibrary,
    /// Rule 702.122c: the number of creatures that crewed this Vehicle this
    /// turn (tapped to pay its crew cost), each once, those that have left
    /// the battlefield since included.
    CreaturesThatCrewedIt,
    /// Rule 702.51c: the number of creatures that convoked the spell this
    /// is (or the permanent it became, 400.7d), those that have left the
    /// battlefield since included.
    CreaturesThatConvokedIt,
    /// Rule 702.164b: its total toxic value, the sum of the N of its toxic
    /// abilities ("its total toxic value").
    TotalToxicValue,
    /// Rule 702.45a: its points of bushido, the sum of the N of its bushido
    /// abilities ("for each point of bushido it has"), an X as it is now.
    TotalBushido,
    /// "The number of times this creature has mutated" (rule 702.140c):
    /// how many spells have merged with it, by mutating.
    TimesMutated,
    /// The number of colored mana symbols in its mana cost (rules 107.4,
    /// 202.1): each symbol once, whatever its colors ({R/G}{G}{G/W} is
    /// three; a Phyrexian or monocolored hybrid symbol is colored, a
    /// generic, {X} or {C} symbol isn't).
    ColoredManaSymbols,
    /// "For each time it was kicked" (rule 702.33d): the number of its
    /// kicker costs that were paid as it was cast (702.33f: each of
    /// "kicker [A] and/or [B]" once), of a spell or of the permanent it
    /// became (400.7d); 0 for one that wasn't kicked.
    TimesKicked,
    /// "For each additional [cost] you paid" (rule 118.8): how many times the
    /// spell's additional cost at this position that may be paid any number
    /// of times (`Ability::RepeatableAdditionalCost`) was paid as it was
    /// cast.
    TimesPaid(usize),
    /// The number of the Auras and Equipment matching the filter that were
    /// attached to it as it last existed on the battlefield (rules 603.10a,
    /// 608.2h: "for each Aura you controlled that was attached to it"),
    /// each judged as it was then, "you" being this ability's controller;
    /// for a permanent still on the battlefield, those attached to it now
    /// ("for each Aura and Equipment attached to [this]", counted from
    /// last known information once it has left, 608.2h).
    AttachedWhenItLeft(ObjectFilter),
    /// "For each [filter] it devoured" (rule 702.82b): the permanents it
    /// sacrificed to its devour ability as it entered that match the
    /// filter, each judged as it last existed (603.10a). Likewise "the number
    /// of [filter] sacrificed as it entered"
    /// (`StaticAbility::AsEntersSacrifice`).
    Devoured(ObjectFilter),
}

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

/// A number summarizing several objects (`Amount::Aggregate`).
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
pub enum Aggregate {
    Count,
    TotalPower,
    /// Their total power, each as it last existed on the battlefield (rule
    /// 608.2h: "the total power of the sacrificed creatures"); its current
    /// power for one still there.
    TotalPowerAsLastExisted,
    /// Their total toughness.
    TotalToughness,
    /// Their total mana value (rule 701.17d: "the milled card's mana
    /// value" when several were milled is the sum).
    TotalManaValue,
    /// The total mana spent to cast them (rule 601.2h; 400.7d: a permanent
    /// remembers the mana spent on the spell it was): 0 for those that
    /// weren't cast, so "if none of them were cast or no mana was spent to
    /// cast them" is a total of 0.
    TotalManaSpentToCast,
    /// The greatest power among them (0 if none).
    GreatestPower,
    /// The greatest mana value among them (0 if none; rule 202.3).
    GreatestManaValue,
    /// The greatest toughness among them (0 if none).
    GreatestToughness,
    /// The least power among them (0 if none; rule 208.1): "the creature
    /// with the least power", "if it has the least power or is tied for
    /// least power among creatures on the battlefield".
    LeastPower,
    /// The least mana value among them (0 if none; rule 202.3): "with the
    /// lowest mana value".
    LeastManaValue,
    /// The least toughness among them (0 if none): "a creature with the
    /// least toughness among creatures you control" (bolster, rule
    /// 701.39a).
    LeastToughness,
    /// The number of different powers among them (rule 208.1: a creature's
    /// power is a number; objects without one don't count).
    DistinctPowers,
    /// The number of basic land types among them (rule 305.6: Plains,
    /// Island, Swamp, Mountain and Forest), as domain counts "basic land
    /// types among lands you control".
    BasicLandTypes,
    /// The number of colors among them (rule 105.1; colorless isn't a
    /// color, 105.2c).
    DistinctColors,
    /// The number of different subtypes of that card type among them
    /// ("planeswalker types among planeswalkers you control"): rule 205.3
    /// ties each subtype to a card type, so a planeswalker that is also a
    /// Human Soldier creature has one planeswalker type (205.3j). A save
    /// from before the card type was named loads as planeswalker types.
    DistinctSubtypes(CardType),
    /// The number of different mana values among them.
    DistinctManaValues,
    /// Rules 700.8 / 700.8a-c: the number of creatures among them in a
    /// party: the most that can each fill a different one of the Cleric,
    /// Rogue, Warrior and Wizard slots, each creature filling only one
    /// (0 to 4; 4 is a full party). Over the creatures a player controls,
    /// it's the number of creatures in their party.
    PartySize,
    /// Rules 702.1 / 107.1: how many of these keyword abilities are found
    /// among them, each counted once ("the number of abilities from among
    /// flying, first strike, ... found among creatures you control").
    KeywordsAmong(Vec<crate::ability::Keyword>),
    /// The number of different names among them (rule 709.4a: each of a
    /// split card's names counts).
    DistinctNames,
    /// Rules 709.5c / 709.5j: the number of unlocked doors among them ("the
    /// number of unlocked doors among Rooms you control").
    UnlockedDoors,
    /// The number of card types among them (rule 205.2a), as delirium
    /// counts "card types among cards in your graveyard".
    DistinctCardTypes,
    /// The number of permanent types among them (rule 110.4: artifact,
    /// battle, creature, enchantment, land and planeswalker): "four or more
    /// permanent types among cards in your graveyard".
    DistinctPermanentTypes,
    /// The number of different color pairs among them that are exactly two
    /// colors (rule 105.5).
    DistinctColorPairs,
    /// The number of counters of this kind among them (rule 122.1:
    /// "loyalty counters among Jaces you control").
    TotalCounters(CounterKind),
    /// The number of counters among them, of every kind together (rule
    /// 122.1: "two or more counters among creatures you control", whether
    /// of one kind or several, on one object or several), as
    /// `Quantity::TotalCounters` counts them on one object.
    TotalCountersOfAllKinds,
    /// The number of mana symbols of this color among their mana costs
    /// (chroma, ability word 207.2c; rules 107.4 / 202.1: a hybrid symbol
    /// with that color counts, 107.4e, as does a Phyrexian one, 107.4f), as
    /// `Quantity::ManaSymbols` counts them on one object. Unlike devotion
    /// (700.5) it isn't limited to permanents.
    ManaSymbols(crate::mana::Color),
    /// "The greatest number of [them] that have a creature type in common"
    /// (rule 205.3m: one that is every creature type has each one in
    /// common with the others); 0 if none has a creature type.
    GreatestNumberSharingACreatureType,
    /// "The greatest number of [them] that share a color" (rule 105.1;
    /// colorless isn't a color, 105.2c): 0 if none has a color.
    GreatestNumberSharingAColor,
    /// "The greatest number of [them] that share a card type" (rule 205.2a:
    /// an artifact creature shares a type with artifacts and with
    /// creatures): 0 if none has a card type.
    GreatestNumberSharingACardType,
    /// "The greatest number of [them] that share all their card types"
    /// (rule 205.2a): that have exactly the same card types as one another,
    /// so an artifact creature shares all of its with another artifact
    /// creature and with neither an artifact nor a creature. One with no
    /// card type has none to share.
    GreatestNumberSharingAllCardTypes,
    /// "The greatest number of [them] with the same name as one another"
    /// (rule 201.2a: objects with a name in common have the same name; a
    /// nameless object shares a name with nothing): for each name, how many
    /// of them have it, the greatest. (Two names in common pairwise but none
    /// common to all three would need three permanents each with two names
    /// overlapping that way, which no cards are.)
    GreatestNumberSharingAName,
    /// The number of different mana costs among them (rule 202.1: {2}{B}
    /// and {1}{B}{B} are different; an object with no mana cost has none
    /// to count).
    DistinctManaCosts,
    /// The number of different kinds of counters among them (rule 122.1:
    /// "three or more different kinds of counters among creatures you
    /// control"); several counters of one kind are one kind.
    DistinctCounterKinds,
}

impl Amount {
    /// "That many", "that much": how many or how much the instruction named
    /// `name` (`Effect::named`) did.
    pub const fn named(name: &'static str) -> Amount {
        Amount::Called(Name::new(name))
    }
    /// "The excess damage" the instruction named `name` dealt (rule 120.4b).
    pub const fn excess_named(name: &'static str) -> Amount {
        Amount::ExcessNamed(Name::new(name))
    }
    /// The number of poison counters the player has (rule 122.1f).
    pub fn poison_counters(player: PlayerRef) -> Amount {
        Amount::PlayerCounters(player, CounterKind::poison())
    }
    /// The number of energy counters the player has (rule 107.14).
    pub fn energy(player: PlayerRef) -> Amount {
        Amount::PlayerCounters(player, CounterKind::energy())
    }
    /// The number of experience counters the player has (rule 122.1).
    pub fn experience(player: PlayerRef) -> Amount {
        Amount::PlayerCounters(player, CounterKind::experience())
    }
    /// One (a serde default).
    pub fn one() -> Amount {
        Amount::Fixed(1)
    }
    /// Is it `Amount::Fixed(1)` (a serde skip test).
    pub fn is_one(&self) -> bool {
        *self == Amount::Fixed(1)
    }
    /// Rules 107.3a / 602.2b: the value announced for X, put in place of
    /// each X in this amount, also inside arithmetic on it ("X plus 1").
    pub fn fix_x(&mut self, x: u32) {
        self.fix_value(&Amount::X, x as i32);
    }

    /// Rules 603.3d / 608.2h: the amount of the event a triggered ability
    /// triggered on, put in place of `Amount::EventAmount` as the ability
    /// is put on the stack (its targets are chosen then).
    pub fn fix_event_amount(&mut self, n: i32) {
        self.fix_value(&Amount::EventAmount, n);
    }

    /// Rule 106.7: this amount with each number that paying an ability's cost
    /// settles ("X", "the sacrificed creature's mana value") put at one: with
    /// no cost paid it's unknown, not zero.
    pub(crate) fn once_paid_for(&self) -> Amount {
        let mut amount = self.clone();
        walk::each_amount(&mut amount, &mut |a| {
            if matches!(
                a,
                Amount::X
                    | Amount::LastCount
                    | Amount::Called(Name::PAID)
                    | Amount::Quantity {
                        of: Objects::PaidForCost
                            | Objects::PermanentsPaidForCost
                            | Objects::Called(Name::PAID)
                            | Objects::LastSacrificed,
                        ..
                    }
            ) {
                *a = Amount::one();
            }
        });
        amount
    }

    /// Each `which` (`X`, `EventAmount`) in this amount replaced by
    /// `value`, also inside arithmetic on it.
    fn fix_value(&mut self, which: &Amount, value: i32) {
        walk::each_amount(self, &mut |a| {
            if a == which {
                *a = Amount::Fixed(value);
            }
        });
    }

    /// Rule 201.5a: "[the object that created this token]"
    /// (`SourceRelation::CreatedIt`) bound to that object, in a number an
    /// ability of the token it's creating computes, so that a copy of the
    /// token names the same object.
    pub(crate) fn bind_creator(&mut self, creator: crate::ids::ObjectId) {
        walk::each_predicate(self, &mut |p| {
            if *p == Predicate::Source(SourceRelation::CreatedIt) {
                *p = Predicate::Source(SourceRelation::Named(creator));
            }
        });
    }

    /// Rule 107.1b: a calculation that determines the result of an effect
    /// and yields a negative number uses zero instead: "+X/+X, where X is
    /// its power" with a negative power is +0/+0. The amount, or 0 when
    /// it's negative.
    pub fn at_least_zero(amount: Amount) -> Amount {
        Amount::IfElse {
            condition: Box::new(Condition::AmountAtLeast {
                amount: amount.clone(),
                n: 0,
            }),
            then: Box::new(amount),
            otherwise: Box::new(Amount::Fixed(0)),
        }
    }

    /// The number of events matching `event` this turn.
    pub fn count_this_turn(event: EventFilter) -> Amount {
        Amount::CountEvents {
            event,
            window: Window::ThisTurn,
        }
    }
    /// "The number of times you've cast your commander from the command zone
    /// this game" (rules 903.3, 903.8): the spells you cast from there this
    /// game that were your commander, the one being cast included.
    pub fn times_commander_cast() -> Amount {
        Amount::CountEvents {
            event: EventFilter::cast(
                crate::ability::Who::You,
                ObjectFilter::spell().commander().you_own(),
            )
            .from(crate::target::FilterZone::Command),
            window: Window::ThisGame,
        }
    }
    /// Rule 700.11: "the number of times you descended this turn": the
    /// permanent cards put into your graveyard from anywhere this turn.
    pub fn times_descended_this_turn() -> Amount {
        Amount::count_this_turn(EventFilter::descended(crate::ability::Who::You))
    }
    /// "The amount of life you gained this turn" (rule 119.9).
    pub fn life_gained_this_turn() -> Amount {
        Amount::SumEvents {
            event: EventFilter::life_gained(crate::ability::Who::You),
            window: Window::ThisTurn,
        }
    }
    /// "The number of [kind] counters you've lost this turn": those removed
    /// from you, paying them included ("you've paid or lost four or more
    /// {E} this turn", rules 107.14, 122.1).
    pub fn your_counters_lost_this_turn(counter: CounterKind) -> Amount {
        use crate::event::EventPredicate;
        Amount::SumEvents {
            event: EventFilter::new(crate::event::EventKind::CountersRemoved)
                .with(EventPredicate::Counter(counter))
                .with(EventPredicate::CountersOnPlayer(crate::ability::Who::You)),
            window: Window::ThisTurn,
        }
    }
    /// "The number of cards you've discarded this turn" (rule 701.9a).
    pub fn cards_discarded_this_turn() -> Amount {
        Amount::count_this_turn(EventFilter::discarded(crate::ability::Who::You))
    }
    /// "The number of [filter] spells you've cast this turn" (rule 601.2i,
    /// including one being cast right now), judged as they were cast.
    pub fn spells_cast_this_turn(spells: ObjectFilter) -> Amount {
        Amount::count_this_turn(EventFilter::cast(crate::ability::Who::You, spells))
    }
    /// "For each [pattern] spell cast before it this turn" (rules 601.2i,
    /// 702.40a): the spells matching `spells` cast this turn before `it`
    /// (a spell) was.
    pub fn spells_cast_this_turn_before(spells: EventFilter, it: Objects) -> Amount {
        Amount::count_this_turn(spells.with(EventPredicate::CastBefore(it)))
    }
    /// "The number of cards you've drawn this turn" (rule 121.1).
    pub fn cards_drawn_this_turn() -> Amount {
        Amount::count_this_turn(EventFilter::drew(crate::ability::Who::You))
    }
    /// "The number of cards put into [player]'s graveyard from their
    /// library this turn" (rules 400.3, 603.10: a look back at the turn's
    /// zone changes).
    pub fn cards_put_into_graveyard_from_library_this_turn(player: PlayerRef) -> Amount {
        Amount::count_this_turn(
            EventFilter::new(EventKind::ZoneChange)
                .from(FilterZone::Library)
                .to(FilterZone::Graveyard)
                .with(EventPredicate::PlayerIs(player)),
        )
    }
    /// "The number of creatures that died this turn" (rule 700.4: put into
    /// a graveyard from the battlefield).
    pub fn creatures_died_this_turn() -> Amount {
        Amount::count_this_turn(EventFilter::dies(ObjectFilter::creature()))
    }
}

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

impl From<i32> for Amount {
    fn from(n: i32) -> Self {
        Amount::Fixed(n)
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

/// A condition on the game state, evaluated when the effect runs
/// (or, for triggered abilities, also when the ability triggers: rule 603.4).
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
#[walk(node = condition)]
pub enum Condition {
    /// "If you [win the bidding]", "if that player is you": both references
    /// name the same one player.
    SamePlayer(PlayerRef, PlayerRef),
    /// "If you're the monarch" (rule 726.1): one of these players is.
    IsMonarch(PlayerRef),
    /// "If you were the monarch as the turn began": one of these players
    /// was, whoever is now.
    WasMonarchAsTurnBegan(PlayerRef),
    /// "if this spell/permanent was kicked" (rule 702.33e; 607.2i: linked
    /// to the kicker ability, it asks whether that cost was paid).
    Kicked,
    /// "If it was kicked with its [A] kicker" (rule 702.33f): the kicker
    /// cost at this position (0 for [A], 1 for [B]) was paid; linked to
    /// that kicker ability.
    KickedWith(usize),
    /// Rules 700.1 / 603.10: an event matching the pattern happened in the
    /// window ("if you attacked this turn", "if a creature died this
    /// turn", "if an opponent was dealt noncombat damage last turn").
    Happened {
        event: EventFilter,
        window: Window,
    },
    /// "If it would [do something]", about a spell on the stack: resolved
    /// right now, it would make an event matching the pattern happen,
    /// whatever anyone chooses in it and however its random picks come out
    /// (`engine::suppose`). The event is its own doing with
    /// `EventPredicate::CauseControlledBy`.
    WouldResolvingCause {
        spell: Objects,
        event: Box<EventFilter>,
    },
    /// "during your turn".
    YourTurn,
    /// "As long as you have an enduring story" / "if you have an enduring
    /// story" (rule 702.195b).
    YouHaveEnduringStory,
    /// "As long as you have the city's blessing" / "if you have the city's
    /// blessing" (rule 702.131c).
    YouHaveCitysBlessing,
    /// "During combat" (rule 506.8c: during any combat phase this turn)
    /// or, with `before_blockers`, "during combat before blockers are
    /// declared" (506.8b: before the declare blockers step begins). As an
    /// activation condition, "activate only during combat" (506.8g).
    DuringCombat {
        before_blockers: bool,
    },
    /// A spell or ability that targets an object matching the filter is
    /// resolving (rule 115.1): "if a spell or ability that targets that
    /// creature would cause a source to deal damage", as the condition of a
    /// prevention effect.
    ResolvingTargets(ObjectFilter),
    /// "During combat after blockers are declared" (rule 506.8b): once the
    /// declare blockers step of this combat has begun; 506.8f: never in a
    /// combat whose declare blockers step is skipped.
    DuringCombatAfterBlockers,
    /// "Once during each of your turns, you may play ..." (rule 601.3: the
    /// effect allowing it limits it): the source's permission hasn't been
    /// used this turn.
    PermissionUnusedThisTurn,
    /// "After [the active player's] upkeep step" (rule 503.2: once the
    /// turn's first upkeep step has ended, additional upkeep steps
    /// included).
    AfterUpkeep,
    /// "Before attackers are declared" (rule 506.8a: before the declare
    /// attackers step begins; 506.8d: of the turn's first combat; 506.8e:
    /// if the turn has no combat, before its first main phase ends).
    BeforeAttackersDeclared,
    /// "Only before the combat damage step" (rule 506.8d: of the turn's
    /// first combat; 506.8e: if that combat has no combat damage step,
    /// before its declare attackers step ends; if the turn has no combat,
    /// before its first main phase ends).
    BeforeCombatDamageStep,
    /// "During [your upkeep]" (with `YourTurn`): the current step is this
    /// one.
    DuringStep(crate::turn::Step),
    /// All of these hold.
    All(Vec<Condition>),
    /// At least one of these holds ("if you've scried or surveilled this
    /// turn").
    Any(Vec<Condition>),
    /// "This is in [one of these zones]", the object it is now (rules
    /// 113.6b, 400.7: one that has changed zones since is another object):
    /// "if [this] is in the command zone or on the battlefield" (eminence).
    /// A static ability under it that names the command zone works there.
    ThisIsIn(Vec<crate::target::FilterZone>),
    /// "If this spell was cast from a graveyard" (rule 601.2a: the card
    /// moved from that zone to the stack).
    CastFromGraveyard,
    /// "[You may cast this card from your graveyard.] If you do" / "if you
    /// cast it this way" (rules 601.3, 400.7d): cast by its own ability
    /// that says so, not by another permission.
    CastByItsPermission,
    /// "As long as [anchor word] was chosen" (rule 614.12c): the source's
    /// as-enters anchor word choice (0 or 1), or the combination of
    /// abilities chosen (`Ability::as_enters_choose_abilities`). Rule
    /// 607.2m: an ability preceded by an anchor word is linked to the
    /// ability that chose it.
    AnchorWordChosen(usize),
    /// "If [Goblin] was chosen" (rules 607.2d, 614.12a): the source's
    /// chosen type (a creature type, or a basic land type) as it entered
    /// is this one; none chosen, it isn't ("choose white Citizen, blue
    /// Camarid, ... create a token of the chosen color and type").
    ChosenTypeIs(String),
    /// The color chosen as this resolves, or the source's chosen color, is
    /// this one (rules 105.4, 607.2d).
    ChosenColorIs(crate::mana::Color),
    /// "The chosen color" names a color (rule 607.2d: the source's color
    /// chosen as it entered): a permanent put onto the battlefield without
    /// its as-enters choice has none, and a state trigger about the chosen
    /// color (603.8, "when you control no permanents of the chosen color")
    /// stays quiet while this is false.
    ColorChosen,
    /// A number was chosen for the source (rule 607.2d, linked to its
    /// choice): while this is false, "the chosen number" is undefined, so
    /// what refers to it does nothing (607.5a: a permanent that became a copy
    /// after it entered). `Amount::ChosenNumber` alone is then 0.
    NumberChosen,
    /// "X is [amount] as you cast this spell" (rule 107.3c), in an
    /// `Ability::CastOnly`: the X announced for the spell's cost is that
    /// number; when the cost with {X} isn't paid, X is still that number.
    XIs(Box<Amount>),
    /// "If it was cast" (rule 601.2i), whoever cast it.
    WasCast,
    /// "If you cast it" (rules 601.2a, 601.2i): you, not another player whose
    /// spell you've gained control of since. "Another spell you've cast this
    /// turn" counts this one when it holds.
    YouCastIt,
    /// "If you cast it any time a sorcery couldn't have been cast" (rule
    /// 307.5a), carried from the spell to the permanent it became.
    CastWhenSorceryCouldnt,
    /// "If [condition] as you cast this spell" (rule 601.2i): the condition
    /// is judged as the spell becomes cast (for its caster, with the card
    /// as "this") and the result kept on the spell; as it resolves, this
    /// holds if it held then (608.2h: not judged again) and it was "you" who
    /// cast it (`YouCastIt`).
    WhenCast(Box<Condition>),
    /// "If you cast it from your hand", "if this spell was cast from your
    /// hand" (rule 601.2a): you cast it (`YouCastIt`), and from your own
    /// hand, not another player's.
    CastFromHand,
    /// "If this spell was cast using teamwork" (rule 702.194b: its caster
    /// declared the intention to pay its teamwork cost).
    CastUsingTeamwork,
    /// "If its [sneak / evoke] cost was paid", "if it was cast using
    /// web-slinging" (rule 118.9: that alternative cost was paid to cast
    /// the spell it is or was; 702.190b, 702.74a, 702.188a), carried from the
    /// spell to the permanent it became (400.7d).
    AlternativeCostPaid(crate::action::AlternativeCost),
    /// "If a cycling ability of [filter card] would cause [this]" (rules
    /// 702.29a, 608.2, 614.1a): the spell or ability being resolved now is
    /// a cycling ability (typecycling included) whose source matches. For
    /// a replacement of a draw that instruction causes ("if a cycling
    /// ability of another nonland card would cause you to draw a card");
    /// that source is then `Objects::Affected` for what happens instead.
    ResolvingCyclingAbilityOf(crate::target::ObjectFilter),
    /// "If a [modular] triggered ability would [do this]" (rules 608.2,
    /// 614.1a): the ability being resolved now is a triggered ability of
    /// that keyword (`mechanics::triggered_keyword`), whoever controls it.
    ResolvingTriggeredAbilityOf(crate::ability::KeywordAbility),
    /// "If the gift was promised" / "if its gift cost was paid" (rules
    /// 702.174b, 702.174k), of the spell the source is or was.
    GiftPromised,
    /// Rules 702.175a-b: "if its offspring cost was paid", of the spell
    /// the source is or was: the offspring ability at this position among
    /// its offspring abilities (each instance triggers only on its own
    /// payment).
    OffspringPaid(usize),
    /// "If this spell's additional cost was paid" (rule 118.8b: its
    /// optional additional cost, `Ability::OptionalAdditionalCost`), carried
    /// from the spell to the permanent it became (400.7d). "If a [quality] was
    /// beheld" is this too: what was beheld may have changed since (701.4b).
    AdditionalCostPaid,
    /// "If [the option] was [sacrificed / paid]" for a spell's cost with
    /// several options (rules 118.8, 601.2b, `Cost::OneOf`): the option at
    /// this position was the one paid ("sacrifice a creature or sacrifice a
    /// modified creature. If the modified creature was sacrificed": the
    /// second option, whatever the creature sacrificed for the first was),
    /// carried from the spell to its copies (707.10) and to the permanent
    /// it became (400.7d).
    CostOptionPaid(usize),
    /// "If you sacrificed a permanent this way" (this resolution).
    YouSacrificedThisWay,
    /// Rule 732.1: "if it's day" / "if it's night" / "if it's neither day
    /// nor night" (`None`). Build it with `Condition::is_day` / `is_night`.
    DayNight(Option<crate::mechanics::day_night::DayNight>),
    /// A computed number is at least `n` ("if X is 10 or more", "if you
    /// have 30 or more life", "if creatures you control have total power 8
    /// or greater").
    AmountAtLeast {
        amount: Amount,
        n: i32,
    },
    /// "If you've completed a dungeon" / "if you haven't completed Tomb of
    /// Annihilation" (`Not`) (rule 309.7): the controller has completed this
    /// dungeon, or any, this game.
    CompletedDungeon(Option<crate::card::OracleId>),
    /// A computed number is exactly `n` ("if that player has exactly 13
    /// life").
    AmountEquals {
        amount: Amount,
        n: i32,
    },
    /// A computed number is a prime number ("if you control a prime number
    /// of lands"): arithmetic over the integers of rule 107.1, no rule of
    /// its own; 0, 1 and negative numbers aren't prime.
    AmountIsPrime(Amount),
    /// A computed number is odd ("count the number of permanents. If the
    /// number is odd, ..."): arithmetic, as `AmountIsPrime`; 0 is even.
    AmountIsOdd(Amount),
    /// The first object `what` denotes matches the filter, judged by how it
    /// is now or last existed (rule 608.2h): "if it's a creature card",
    /// "if this creature is attacking", "if it was attacking".
    Matches {
        what: Objects,
        filter: ObjectFilter,
    },
    /// The first spell or ability `what` denotes is what a "target spell or
    /// ability [...]" phrase describes ("if it's controlled by the chosen
    /// player and if it targets you or a permanent you control"), asked of
    /// it as it is now (rules 608.2c, 115.9b). Whether it could be targeted
    /// doesn't matter.
    SpellOrAbilityMatches {
        what: Objects,
        filter: crate::target::TargetFilter,
    },
    Not(Box<Condition>),
    /// "If [a player among `players`] ..." ("if an opponent has more cards
    /// in hand than you"): the condition holds for at least one of them,
    /// with `PlayerRef::ThatPlayer` / `ControllerFilter::ThatPlayer` bound
    /// to that player (rule 102.2: in a two-player game, "an opponent" is
    /// the other player; in multiplayer each opponent is asked about).
    ForAnyPlayer {
        players: PlayerRef,
        condition: Box<Condition>,
    },
}

/// Rule 601.2i: what the spell's text judges "as you cast this spell"
/// (`Condition::WhenCast`, `Amount::WhenCast`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum WhenCast {
    Condition(Condition),
    Amount(Amount),
}

/// Rule 601.2i: every condition and amount the card's text judges "as you
/// cast this spell" / "if you cast it" (`Condition::WhenCast`,
/// `Amount::WhenCast`), wherever it sits in its abilities: the spell's own
/// effects, modes or amounts, and the triggered and static abilities of
/// the permanent it becomes (addendum on an Aura's "when this enters"). They're found through the
/// text's serialized form, which reaches every nested part of the
/// vocabulary (the two enums share no variant name, so a value reads as
/// one or the other).
pub(crate) fn when_cast_parts(abilities: &[crate::ability::Ability]) -> Vec<WhenCast> {
    #[derive(Default)]
    struct Parts(Vec<WhenCast>);
    impl Parts {
        fn add(&mut self, part: WhenCast) {
            if !self.0.contains(&part) {
                self.0.push(part);
            }
        }
    }
    impl walk::Visitor for Parts {
        fn condition(&mut self, c: &mut Condition) -> bool {
            if let Condition::WhenCast(c) = c {
                self.add(WhenCast::Condition((**c).clone()));
                return false;
            }
            true
        }
        fn amount(&mut self, a: &mut Amount) -> bool {
            if let Amount::WhenCast(a) = a {
                self.add(WhenCast::Amount((**a).clone()));
                return false;
            }
            true
        }
    }
    let mut parts = Parts::default();
    abilities.to_vec().walk(&mut parts);
    parts.0
}

impl Condition {
    /// "Before the end step" (rule 513): this turn hasn't had an end step
    /// begin, nor reached its cleanup step without one.
    pub fn before_end_step() -> Condition {
        use crate::turn::Step;
        Condition::Not(Box::new(Condition::Any(vec![
            Condition::Happened {
                event: EventFilter::new(crate::event::EventKind::StepBegan)
                    .with(crate::event::EventPredicate::Step(Step::End)),
                window: Window::ThisTurn,
            },
            Condition::DuringStep(Step::Cleanup),
        ])))
    }
    /// Pack tactics: "if you attacked with creatures with total power `n`
    /// or greater this combat" (rules 207.2c, 508.1: each attacker's power
    /// as it was declared, in this combat's attacks).
    pub fn completed_dungeon(which: Option<crate::card::OracleId>) -> Condition {
        Condition::CompletedDungeon(which)
    }
    /// "If you attacked with `n` or more creatures this turn" (rule 508.1):
    /// in whichever of its combats, each creature once.
    pub fn attacked_with_creatures_this_turn(n: i32) -> Condition {
        Condition::AmountAtLeast {
            amount: Amount::CountDistinct {
                event: EventFilter::attacked(crate::ability::Who::You),
                window: Window::ThisTurn,
                role: crate::target::EventRole::Object,
            },
            n,
        }
    }
    /// Pack tactics, as above.
    pub fn attacked_with_total_power(n: i32) -> Condition {
        Condition::AmountAtLeast {
            amount: Amount::AttackersTotalPower {
                event: EventFilter::attacked(crate::ability::Who::You),
                window: Window::ThisCombat,
            },
            n,
        }
    }
    /// "If this permanent is on the battlefield": whether the source is
    /// on the battlefield now (rule 400.7: once it has left, even for a
    /// moment, it's a new object, so this is false). Unlike `Matches` on
    /// `Objects::This`, which judges an object that left by its last
    /// known information (rule 608.2h: "if it was attacking"), this asks
    /// about the present only.
    pub fn this_on_battlefield() -> Condition {
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().this()),
                what: Aggregate::Count,
            },
            n: 1,
        }
    }
    /// "As long as this card is in your graveyard" (rule 113.6b: an
    /// ability that says it works in its owner's graveyard; with it, a
    /// static ability works there, `StaticAbility::Conditional`).
    pub fn this_card_in_your_graveyard() -> Condition {
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::card_in_graveyard().you_own(),
        }
    }
    /// Rule 113.6b: whether this condition says its source is in a
    /// graveyard ("as long as this card is in your graveyard"), so a static
    /// ability under it works there.
    pub(crate) fn says_this_in_graveyard(&self) -> bool {
        match self {
            Condition::Matches {
                what: Objects::This,
                filter,
            } => filter.zone == crate::target::FilterZone::Graveyard,
            Condition::All(cs) => cs.iter().any(Condition::says_this_in_graveyard),
            _ => false,
        }
    }
    /// "If this card is in the command zone" (rule 113.6b).
    pub fn this_in_command_zone() -> Condition {
        Condition::ThisIsIn(vec![crate::target::FilterZone::Command])
    }
    /// "[This] is in the command zone or on the battlefield" (rule 113.6b:
    /// eminence): with it, a static ability works in both
    /// (`StaticAbility::Conditional`).
    pub fn this_in_command_zone_or_on_battlefield() -> Condition {
        use crate::target::FilterZone::{Battlefield, Command};
        Condition::ThisIsIn(vec![Command, Battlefield])
    }
    /// Rule 113.6b: whether this condition says its source is (or may be) in
    /// the command zone, so a static ability under it works there.
    pub(crate) fn says_this_in_command_zone(&self) -> bool {
        match self {
            Condition::ThisIsIn(zones) => zones.contains(&crate::target::FilterZone::Command),
            Condition::All(cs) | Condition::Any(cs) => {
                cs.iter().any(Condition::says_this_in_command_zone)
            }
            _ => false,
        }
    }
    /// "As long as [this] isn't on the battlefield" (rule 113.6b: written
    /// with `Ability::while_not_on_the_battlefield`).
    pub fn this_isnt_on_the_battlefield() -> Condition {
        // Where it is now: `Matches` would judge one that just died as it
        // last was on the battlefield (608.2h).
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().this()),
                what: Aggregate::Count,
            },
            n: 1,
        }))
    }
    /// "As long as this spell is on the stack" (rule 113.6g: an ability of a
    /// spell that says it works on the stack; with it, a static ability
    /// works there, `StaticAbility::Conditional`).
    pub fn this_spell_on_the_stack() -> Condition {
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::spell(),
        }
    }
    /// Rule 113.6g: whether this condition says its source is on the stack,
    /// so a static ability under it works there.
    pub(crate) fn says_this_on_the_stack(&self) -> bool {
        match self {
            Condition::Matches {
                what: Objects::This,
                filter,
            } => filter.zone == crate::target::FilterZone::Stack,
            Condition::All(cs) => cs.iter().any(Condition::says_this_on_the_stack),
            _ => false,
        }
    }
    /// Rule 601.3: whether this condition limits a play permission to once
    /// each turn (`PermissionUnusedThisTurn`, alone or among others): such a
    /// permission is used up when a card is played by it, an unlimited one
    /// of the same permanent isn't.
    pub(crate) fn once_each_turn(&self) -> bool {
        match self {
            Condition::PermissionUnusedThisTurn => true,
            Condition::All(cs) => cs.iter().any(Condition::once_each_turn),
            _ => false,
        }
    }

    /// This condition without its `PermissionUnusedThisTurn` part (`None`
    /// when nothing else is left): for a permission whose "once" is kept by
    /// ending it as it's used (rule 601.3).
    pub(crate) fn without_permission_unused(&self) -> Option<Condition> {
        match self {
            Condition::PermissionUnusedThisTurn => None,
            Condition::All(cs) => {
                let rest: Vec<Condition> = cs
                    .iter()
                    .filter_map(Condition::without_permission_unused)
                    .collect();
                (!rest.is_empty()).then_some(Condition::All(rest))
            }
            c => Some(c.clone()),
        }
    }

    /// An event matching `event` happened this turn.
    pub fn happened_this_turn(event: EventFilter) -> Condition {
        Condition::Happened {
            event,
            window: Window::ThisTurn,
        }
    }
    /// Rule 500.7: "if you've begun an extra turn this game" (an extra
    /// turn that was skipped never began, 614.10).
    pub fn began_extra_turn_this_game() -> Condition {
        Condition::Happened {
            event: EventFilter::new(crate::event::EventKind::TurnBegan)
                .by(crate::ability::Who::You)
                .with(crate::event::EventPredicate::ExtraTurn),
            window: Window::ThisGame,
        }
    }
    /// "[It's] your first upkeep" (rule 503.1) as that step has begun: no
    /// other upkeep step of yours has this game. One that was skipped
    /// (614.10) never began.
    pub fn your_first_upkeep() -> Condition {
        Condition::AmountEquals {
            amount: Amount::CountEvents {
                event: EventFilter::new(crate::event::EventKind::StepBegan)
                    .with(crate::event::EventPredicate::Step(
                        crate::turn::Step::Upkeep,
                    ))
                    .by(crate::ability::Who::You),
                window: Window::ThisGame,
            },
            n: 1,
        }
    }
    /// Rule 700.11: "if you descended this turn": a permanent card was put
    /// into your graveyard from anywhere this turn.
    pub fn descended_this_turn() -> Condition {
        Condition::happened_this_turn(EventFilter::descended(crate::ability::Who::You))
    }
    /// Raid: "if you attacked this turn" (rule 508.1).
    pub fn you_attacked_this_turn() -> Condition {
        Condition::happened_this_turn(EventFilter::attacked(crate::ability::Who::You))
    }
    /// Morbid: "if a creature died this turn" (rule 700.4).
    pub fn creature_died_this_turn() -> Condition {
        Condition::happened_this_turn(EventFilter::dies(ObjectFilter::creature()))
    }
    /// "If an opponent lost life this turn" (rule 119.3).
    pub fn opponent_lost_life_this_turn() -> Condition {
        Condition::happened_this_turn(EventFilter::life_lost(crate::ability::Who::Opponent))
    }
    /// "If you've scried this turn" (rule 701.22d: a scry is complete even
    /// if some or all of it was impossible; scry 0 is no scry, 701.22b).
    pub fn you_scried_this_turn() -> Condition {
        Condition::happened_this_turn(EventFilter::scried(crate::ability::Who::You))
    }
    /// "If you've surveilled this turn" (rules 701.25c-d, likewise).
    pub fn you_surveilled_this_turn() -> Condition {
        Condition::happened_this_turn(EventFilter::surveilled(crate::ability::Who::You))
    }
    /// "If an opponent was dealt noncombat damage [this turn / last turn]"
    /// (rule 120.2b: damage dealt by a spell or ability).
    pub fn opponent_dealt_noncombat_damage(window: Window) -> Condition {
        Condition::Happened {
            event: EventFilter::player_dealt_damage(crate::ability::Who::Opponent, Some(false)),
            window,
        }
    }
    /// "If you've activated a loyalty ability this turn" (rule 606.2).
    pub fn you_activated_loyalty_ability_this_turn() -> Condition {
        Condition::happened_this_turn(
            EventFilter::new(EventKind::AbilityActivated)
                .by(crate::ability::Who::You)
                .with(EventPredicate::LoyaltyAbility),
        )
    }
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
fn saved_sacrifice<'de, D: serde::Deserializer<'de>>(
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

/// What damage is dealt to (rule 120.1: players, creatures, planeswalkers).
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
#[walk(node = damage_to)]
pub enum DamageTo {
    /// The target (object or player) at this index.
    Target(usize),
    /// "That creature", "that permanent or player": what the trigger event
    /// was about.
    That(That),
    /// Every chosen target, `Amount::Listings` times each for divided
    /// damage (rule 601.2d).
    EachTarget,
    /// Every chosen target from this index on (rules 115.1, 601.2c: the
    /// targets of the later "target" words, "deals damage equal to its
    /// power to each of X target creatures" after "target creature you
    /// control"); an object an earlier word also chose is dealt damage too.
    EachTargetFrom(usize),
    /// These players; the amount is each one's own (`PlayerRef::ThatPlayer`
    /// is the one being dealt it, unless an outer `Effect::ForEachPlayer`
    /// already bound it: "deals damage to each player equal to the number of
    /// creatures that player controls").
    Players(PlayerRef),
    /// Every object matching the filter.
    Each(ObjectFilter),
    /// "The player or planeswalker [it]'s attacking" (rule 508.1b), for the
    /// first object `Objects` denotes (as it is now or last existed); a
    /// creature attacking a battle names nothing.
    WhatItAttacks(Objects),
    /// "Each creature deals damage to itself" (rules 120.1, 120.4a): each
    /// source of a `DealDamage` deals its damage to itself only, all at the
    /// same time. Means nothing elsewhere (a shield protects nothing).
    Itself,
    /// "Each creature deals damage to its controller" (rules 120.1, 120.3,
    /// 120.4a): each source of a `DealDamage` deals its damage to the
    /// player who controls it (as it is, or last existed, 608.2h), all at
    /// the same time, so a player several sources damage is dealt damage
    /// once (603.2c). As the recipient of a redirection ("that damage is
    /// dealt to that source's controller instead", 614.9), the source's
    /// controller as the damage would be dealt. Means nothing elsewhere (a
    /// shield protects nothing).
    ItsController,
    /// "Each Aura attached to a creature deals damage to the creature it's
    /// attached to" (rules 120.1, 120.4a): each source of a `DealDamage`
    /// deals its damage to the permanent it's attached to (as it is, or last
    /// existed, 608.2h), all at the same time. Means nothing elsewhere (a
    /// shield protects nothing).
    WhatItsAttachedTo,
    /// All of these at once ("each creature with flying and each player"):
    /// one instruction dealing its damage to every one of them at the same
    /// time (rule 120.4d). For a `DamageShield`, one shield shared by all
    /// of them ("you and/or permanents you control").
    Several(Vec<DamageTo>),
}

/// The target at that index.
impl From<usize> for DamageTo {
    fn from(index: usize) -> DamageTo {
        DamageTo::Target(index)
    }
}

impl From<That> for DamageTo {
    fn from(that: That) -> DamageTo {
        DamageTo::That(that)
    }
}

impl From<PlayerRef> for DamageTo {
    fn from(who: PlayerRef) -> DamageTo {
        DamageTo::Players(who)
    }
}

/// "Prevent [all / the next N] damage that would be dealt to [to] this turn
/// [by source]" (rules 615.7-615.9) or "... is dealt to [recipient] instead"
/// (rule 614.9): a shield from a resolved spell or ability, until end of
/// turn. Built with `DamageShield::to(..)` and its modifiers, then
/// `.effect()`.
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
pub struct DamageShield {
    /// What it protects. `Target(i)` protects that target, and
    /// `Several(..)` everything listed with one shield (so "the next 2
    /// damage" counts across all of them); rule 615.11: `EachTarget`,
    /// `Players(..)` and `Each(..)` give each player or object its own
    /// shield (`EachTarget` with `Amount::Listings` for a divided amount,
    /// 601.2d). `Each(..)` objects are the ones that match as the shield is
    /// created only for a shield each ("the next N damage that would be
    /// dealt to each creature", 615.11); otherwise they're judged as the
    /// damage would be dealt, later arrivals included (611.2c).
    pub to: DamageTo,
    /// Rule 609.7: only damage from the object this denotes ("a source of
    /// your choice", chosen by an earlier instruction); none, no shield.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Objects>,
    /// Rule 615.9: the damage's source must have these properties as it
    /// would deal the damage (judged ignoring its zone, 609.7c), or the
    /// damage isn't prevented or replaced and the shield isn't used up:
    /// "by sources of the color of your choice", "by unblocked creatures".
    /// The source's choices (its chosen color) are fixed as it's created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recheck: Option<ObjectFilter>,
    /// Only combat (`Some(true)`) or noncombat damage (rule 120.2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combat: Option<bool>,
    /// Rule 615.8: "the next time ... would deal damage": only the next
    /// instance of damage, then the shield ends.
    #[serde(default)]
    pub next_only: bool,
    /// Rule 615.7: "the next N damage": the shield applies to that much
    /// damage in all, then ends; `None` for all of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<Amount>,
    /// What happens to the damage it applies to.
    #[serde(default)]
    pub action: ShieldAction,
    /// Rule 615.5: an additional effect right after the damage is prevented or
    /// replaced, followed for this effect's controller with its source as
    /// "this" and its targets, the damage's source being `Objects::Triggering`
    /// (`PlayerRef::ControllerOf(That::Triggering)` is "that source's
    /// controller") and `Objects::DamageSource`; `Amount::EventAmount` is the
    /// damage prevented (or redirected, or dealt) this way. It doesn't happen
    /// when nothing was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub then: Option<Box<Effect>>,
    /// Rules 615.8 / 120.3: "the next time [source] would deal damage":
    /// damage the source would deal to anything (any player, any
    /// permanent, one that arrives later too), judged as the damage would
    /// be dealt; `to` is then unused. Built with `DamageShield::dealt_by`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_recipient: bool,
}

/// What a `DamageShield` does to the damage it applies to.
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
pub enum ShieldAction {
    /// Rule 615.1a: prevent it.
    #[default]
    Prevent,
    /// "Prevent all but N of that damage" (rule 615.1a).
    PreventAllBut(u32),
    /// "Prevent half that damage, rounded down" (rules 615.1a, 107.1a).
    PreventHalf,
    /// Rule 614.9: "is dealt to [recipient] instead" (a redirection
    /// effect): the recipient is determined as the shield is created (the
    /// first one the `DamageTo` denotes); if it's no longer a creature,
    /// planeswalker or battle on the battlefield when the damage would be
    /// redirected, the shield does nothing.
    RedirectTo(DamageTo),
    /// Rule 614.1a: "instead [that source deals that much damage to you]
    /// and [then]": the damage is dealt unchanged and the shield's `then`
    /// happens (the shield is used up as a prevention shield would be).
    DealtAnyway,
    /// Rule 614.1a: "[then] instead": the damage isn't dealt and the
    /// shield's `then` happens in its place ("the next time damage would be
    /// dealt to target creature this turn, destroy that creature
    /// instead"). A replacement, not prevention: it applies to damage that
    /// can't be prevented too (615.12), and nothing is prevented this way.
    Replaced,
    /// Rules 614.1a / 701.10g: "it deals double that damage instead" (a
    /// replacement, not prevention: unpreventable damage is doubled too).
    Double,
}

impl DamageShield {
    /// "Prevent all damage that would be dealt to [to] this turn".
    pub fn to(to: DamageTo) -> DamageShield {
        DamageShield {
            to,
            source: None,
            recheck: None,
            combat: None,
            next_only: false,
            amount: None,
            action: ShieldAction::Prevent,
            then: None,
            any_recipient: false,
        }
    }
    /// "Prevent all damage [source] would deal this turn" (rules 609.7,
    /// 120.3): to whatever it would deal damage to, players and
    /// permanents alike, including ones that weren't there as the shield
    /// was created. With `.next_time()`, "the next time [source] would
    /// deal damage this turn, prevent that damage" (615.8).
    pub fn dealt_by(source: Objects) -> DamageShield {
        DamageShield {
            any_recipient: true,
            ..DamageShield::to(DamageTo::Several(vec![])).from(source)
        }
    }
    /// "The next N damage" (rule 615.7).
    pub fn next(mut self, amount: Amount) -> DamageShield {
        self.amount = Some(amount);
        self
    }
    /// "The next time ... would deal damage" (rule 615.8).
    pub fn next_time(mut self) -> DamageShield {
        self.next_only = true;
        self
    }
    /// Only damage from the object `source` denotes (rule 609.7).
    pub fn from(mut self, source: Objects) -> DamageShield {
        self.source = Some(source);
        self
    }
    /// Only damage from sources with these properties (rule 615.9).
    pub fn from_sources(mut self, filter: ObjectFilter) -> DamageShield {
        let mut filter = filter;
        filter.zone = FilterZone::Any;
        self.recheck = Some(filter);
        self
    }
    /// Only damage a spell with these properties would deal (rule 615.10):
    /// not what an ability of such a card would deal (112.1).
    pub fn from_spells(mut self, filter: ObjectFilter) -> DamageShield {
        self.recheck = Some(filter);
        self
    }
    /// Only combat damage.
    pub fn combat(mut self) -> DamageShield {
        self.combat = Some(true);
        self
    }
    /// "It deals double that damage instead" (rule 614.1a).
    pub fn double(mut self) -> DamageShield {
        self.action = ShieldAction::Double;
        self
    }
    /// "Prevent all but N of that damage".
    pub fn all_but(mut self, n: u32) -> DamageShield {
        self.action = ShieldAction::PreventAllBut(n);
        self
    }
    /// "Prevent half that damage, rounded down".
    pub fn half(mut self) -> DamageShield {
        self.action = ShieldAction::PreventHalf;
        self
    }
    /// "... is dealt to [recipient] instead" (rule 614.9).
    pub fn redirect_to(mut self, recipient: DamageTo) -> DamageShield {
        self.action = ShieldAction::RedirectTo(recipient);
        self
    }
    /// "Instead [the damage is dealt] and [then]" (rule 614.1a).
    pub fn dealt_anyway(mut self) -> DamageShield {
        self.action = ShieldAction::DealtAnyway;
        self
    }
    /// "[Effect] instead" (rule 614.1a): the damage isn't dealt, the
    /// effect happens.
    pub fn replaced_by(mut self, effect: Effect) -> DamageShield {
        self.action = ShieldAction::Replaced;
        self.then = Some(Box::new(effect));
        self
    }
    /// "... If damage is prevented this way, [effect]" (rule 615.5).
    pub fn then(mut self, effect: Effect) -> DamageShield {
        self.then = Some(Box::new(effect));
        self
    }
    /// The effect creating this shield.
    pub fn effect(self) -> Effect {
        Effect::DamageShield(self)
    }
    /// The effect creating this shield for damage from "a [filter] source
    /// of your choice" (rules 609.7a, 615.9): the source (any object 609.7a
    /// allows: `Predicate::ChoosableDamageSource`) is chosen as the effect
    /// is created, and must still have the stated quality when it would
    /// deal the damage.
    pub fn from_chosen_source(self, filter: ObjectFilter) -> Effect {
        let mut chosen = filter;
        chosen.zone = FilterZone::Any;
        let candidates = chosen
            .clone()
            .with(crate::target::Predicate::ChoosableDamageSource);
        Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, candidates, 1).named("source"),
            self.from(Objects::named("source"))
                .from_sources(chosen)
                .effect(),
        ])
    }
}

/// Where in a library cards are put (rule 401).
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
pub enum LibraryPosition {
    Top,
    Bottom,
    /// "Its owner puts it on the top or bottom of their library."
    OwnerChooses,
    /// "Its owner puts it into their library [Nth] from the top or on the
    /// bottom" (rules 401.4 / 401.7: the owner chooses; with fewer than N
    /// cards it goes on the bottom).
    OwnerChoosesNthFromTopOrBottom(u32),
    /// Put in and then shuffle (rule 701.24a).
    Shuffled,
    /// "Nth from the top" (rule 401.7: on the bottom of a library with
    /// fewer than N cards).
    NthFromTop(u32),
    /// "Nth from the top" with N computed as the effect puts the card there
    /// (rule 401.7: on the bottom of a library with fewer than N cards);
    /// "just beneath the top X cards" is the (X+1)th (`Amount::Plus(X, 1)`).
    NthFromTopAmount(Amount),
    /// "On the bottom of [their] library in a random order" (rule 401.4:
    /// the order is random, so no player chooses it).
    BottomInRandomOrder,
    /// "On top of [your] library in any order" (rules 401.4 / 608.2d: the
    /// text has the player putting them there choose the order): with
    /// several cards, the controller (or the player the text names, the
    /// effect's chooser) orders them (`EffectChoice::OrderCards`), whoever
    /// owns them.
    TopInAnyOrder,
    /// "On the bottom of [your] library in any order" (rules 401.4 /
    /// 608.2d), ordered as `TopInAnyOrder` is.
    BottomInAnyOrder,
    /// "On top of their owner's library" for several cards at once, the
    /// text saying nobody to order them (rule 401.4: the owner of those
    /// cards may arrange them in any order): each owner orders the cards
    /// going into their library (`EffectChoice::OrderCards`), in APNAP
    /// order.
    TopArrangedByOwner,
    /// "On the bottom of their owner's library" for several cards at once
    /// (rule 401.4), arranged as `TopArrangedByOwner` is.
    BottomArrangedByOwner,
}

/// When `Effect::ExileFromTopUntil` stops.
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
pub enum ExileUntil {
    /// Once a card matching the filter is exiled (the filter is matched
    /// against the card in exile, whatever zone it names).
    Matching(ObjectFilter),
    /// Once the exiled cards' total mana value is at least this.
    TotalManaValueAtLeast(Amount),
    /// Once `count` cards matching the filter have been exiled ("until you
    /// exile two nonland cards with mana value 4 or less"; the count is
    /// computed as it begins, rule 608.2h).
    MatchingCount { filter: ObjectFilter, count: Amount },
}

/// "Put any number of those cards [somewhere]" after revealing
/// (`Effect::RevealUntil`, rule 608.2d): any number of the revealed cards
/// matching `filter`, meeting `together` as a whole ("for each of those
/// colors, a card of that color": `Together::EachMatchesADifferent`).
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
pub struct RevealedChoice {
    pub filter: ObjectFilter,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub together: Vec<crate::target::Together>,
}

/// A cost a player may pay as an effect resolves (rule 118.12: "you may
/// pay ... if you do" / "unless ... pays").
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
pub enum ResolutionCost {
    /// Mana and/or life (rule 119.4: life is paid from the life total).
    Mana { mana: ManaCost, life: i32 },
    /// Pay life equal to a computed amount (rule 119.4: only with at least
    /// that much life; 119.4b: 0 life can always be paid): "pay life equal
    /// to its power", computed as the cost is asked for.
    Life { amount: Amount },
    /// Discard `count` cards (rule 701.9).
    Discard { count: u32 },
    /// "Pay {X}, where X is [amount]" / "unless its controller pays {X}"
    /// with this spell's X / "pay {4} for each creature chosen this way"
    /// (rule 118.12): that much generic mana, computed as the cost is
    /// asked for (608.2h).
    ManaAmount { amount: Amount },
    /// "Pay any amount of {R}" (rules 107.1c, 107.3, 118.12): the payer
    /// chooses how much, like an X, paying it only with mana of this color;
    /// the amount paid is `Amount::X` for what follows.
    AnyAmountOf(crate::mana::Color),
    /// "You may pay [cost] any number of times" (rule 118.12): the payer
    /// names how many times (`Payment::times`), and that many is `Amount::X`
    /// for what follows ("when you pay this cost one or more times", 603.12a).
    ManaAnyNumberOfTimes(crate::mana::ManaCost),
    /// "Pay [its] mana cost [reduced by {N}]" (rules 118.12, 118.7a: the
    /// reduction takes generic mana only): the mana cost of the first object
    /// `of` denotes, as it is or last existed (202.1; an X in it is 0,
    /// 107.3); an object with no mana cost has a cost that can't be paid
    /// (118.6).
    ManaCostOf {
        of: Objects,
        #[serde(default, skip_serializing_if = "is_zero")]
        reduced_by: u32,
    },
    /// "Discard a [filter] card" (rules 118.12, 701.9a): the payer chooses
    /// one matching card in their hand; with none, it can't be paid.
    DiscardMatching { filter: ObjectFilter },
    /// Discard `count` cards at random (rule 701.9b: nobody chooses which);
    /// with fewer cards in hand, it can't be paid (118.3).
    DiscardAtRandom { count: u32 },
    /// Get `count` poison counters (rule 122.1f; "Ward—Get five poison
    /// counters"): a player can always get them.
    Poison { count: u32 },
    /// "Pay {E}{E}" / "pay an amount of {E} equal to ..." (rule 107.14:
    /// remove that many energy counters from yourself), the amount computed
    /// as the cost is asked for (608.2h); 118.3: a player with fewer can't
    /// pay it.
    Energy { amount: Amount },
    /// "Pay any amount of {E}" (rules 107.14, 118.12): the payer chooses
    /// how many of their energy counters to pay, one or more (not paying is
    /// paying none); the amount paid is `Amount::X` for what follows.
    AnyAmountOfEnergy,
    /// "Pay any amount of life" (rules 119.4, 107.1c, 118.12): the payer
    /// chooses how much, one or more up to their life total (not paying is
    /// paying none; 119.8: none while their life total can't change).
    AnyAmountOfLife,
    /// "[Cost A] or [cost B]" (rule 118.12a: "unless that player [does A
    /// or B]"): the payer chooses one of them and pays it, or neither.
    OneOf(Vec<ResolutionCost>),
    /// "[Cost A] and [cost B]" (rule 118.12: "you may pay {1} and discard
    /// a card"): every part paid together, or none; 118.3: if a part can't
    /// be paid, the whole cost can't. The parts paid together are mana and
    /// life (`Mana`, `ManaAmount`), `Discard`, one `Sacrifice` or
    /// `SacrificeSeveral`, and `Perform` (done once the rest is paid); any
    /// other part makes the cost one that can't be paid.
    All(Vec<ResolutionCost>),
    /// Sacrifice a permanent matching the filter (rule 701.21).
    Sacrifice { filter: ObjectFilter },
    /// Sacrifice `count` permanents matching the filter (rule 701.21a);
    /// with fewer than that, the cost can't be paid (rule 118.3).
    SacrificeSeveral { filter: ObjectFilter, count: u32 },
    /// "Waterbend [cost]" (rule 701.67a): the mana, some of whose generic
    /// mana tapped artifacts and creatures may pay ("unless you waterbend
    /// {2}", "ward—waterbend {4}").
    Waterbend { mana: ManaCost },
    /// "Sacrifice a [filter] or discard a [filter] card" (rules 701.21a,
    /// 701.9a): the payer chooses one permanent or card in hand.
    SacrificeOrDiscard {
        sacrifice: ObjectFilter,
        discard: ObjectFilter,
    },
    /// "Behold a [quality]" (rule 701.4a): reveal a matching card from your
    /// hand or choose a matching permanent you control ("You may behold an
    /// Elf. If you do, ..."); nothing moves.
    Behold { filter: ObjectFilter },
    /// "Pay [mana] and exile N cards from your graveyard" (rule 118.12: both
    /// are paid, together, or neither; 118.3: with fewer than N cards in
    /// the payer's graveyard it can't be paid): the cards are named in the
    /// payment (`EffectChoice::PayCost::exile_from_graveyard`).
    ManaAndExileFromGraveyard { mana: ManaCost, count: u32 },
    /// "Pay [mana] and sacrifice a [filter]" (rule 118.12: both are paid,
    /// together, or neither; 118.3: with no such permanent it can't be
    /// paid): the permanent is named in the payment
    /// (`EffectChoice::PayCost::sacrifice`).
    ManaAndSacrifice {
        mana: ManaCost,
        filter: ObjectFilter,
    },
    /// "You may forage" (rules 701.61a, 118.12a): the payer chooses whether
    /// to exile three cards from their graveyard (named in the payment,
    /// `EffectChoice::PayCost::exile_from_graveyard`) or sacrifice a Food,
    /// among the ways they can pay (118.3); paying is foraging
    /// (`GameEvent::Foraged`).
    Forage,
    /// "You may collect evidence N" (rules 701.59a, 118.12): the payer
    /// exiles cards from their graveyard with total mana value N or greater
    /// (named in the payment, `AdditionalCost::CollectEvidence`); 701.59b:
    /// without enough mana value there it can't be paid. N is computed as
    /// the cost is asked for (608.2h). With `and_exile`, "exile it and
    /// collect evidence N": those objects are exiled too, both or neither
    /// (118.12), they can't be among the evidence, and if one of them is
    /// gone it can't be paid; 400.7j: the rest of the effect finds them in
    /// exile. Paying it is collecting evidence (`GameEvent::CollectedEvidence`).
    CollectEvidence {
        amount: Amount,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        and_exile: Option<Objects>,
    },
    /// "Pay [cost] for each [N]" (rule 702.24a: cumulative upkeep's cost,
    /// once for each age counter): `cost` paid `times` times, computed as
    /// it's asked for (608.2h); each instance's choices are made
    /// separately (a hybrid symbol paid either way each time, a different
    /// card discarded each time), then all of it is paid or none
    /// (partial payments aren't allowed). Zero times is paid by doing
    /// nothing. The forms it multiplies: `Mana`, `ManaAmount`, `Life`,
    /// `Discard`, `Sacrifice`, `SacrificeSeveral` and `Perform`; another
    /// form is a cost that can't be paid (118.3).
    Times {
        cost: Box<ResolutionCost>,
        times: Amount,
    },
    /// A cost that is an action (rules 118.1, 118.12: "an opponent gains 1
    /// life", "add {R}", "flip a coin", "gain control of a land you don't
    /// control", "discard your hand", "return a land you control to its
    /// owner's hand"): paying it is doing `effect`, as this ability's
    /// effect, with the payer as `PlayerRef::ThatPlayer` ("unless its
    /// controller discards their hand"); it can be paid unless `payable`
    /// says otherwise (118.3: "a land you don't control" needs one; a hand
    /// can always be discarded, even an empty one).
    Perform {
        effect: Box<Effect>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        payable: Option<Condition>,
    },
}

impl ResolutionCost {
    /// "Unless [the payer] returns a [filter] to its owner's hand" (rules
    /// 118.12, 118.3): the payer chooses one matching permanent (the
    /// filter judged for the payer: "a land you control") and returns it;
    /// with none, it can't be paid. An action as a cost (`Perform`, the
    /// payer as "that player").
    pub fn return_to_hand(filter: crate::target::ObjectFilter) -> ResolutionCost {
        ResolutionCost::Perform {
            effect: Box::new(Effect::seq(vec![
                Effect::choose_objects(PlayerRef::ThatPlayer, filter.clone(), 1).named("returned"),
                Effect::ReturnToHand(Objects::named("returned")),
            ])),
            payable: Some(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(filter),
                    what: Aggregate::Count,
                },
                n: 1,
            }),
        }
    }
}

pub(crate) fn is_zero(n: &u32) -> bool {
    *n == 0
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

/// How long the continuous effects of an `Effect::ForAsLongAs` last: a
/// "for as long as" duration (rule 611.2b), or another stated duration
/// (611.2a) tied to a player's untap step, upkeep or turn.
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
pub enum ForAsLongAs {
    /// "For as long as [this permanent] remains on the battlefield": until
    /// it leaves (rule 400.7: it's a new object afterwards).
    SourceRemainsOnBattlefield,
    /// "For as long as you control [this permanent]": until it leaves the
    /// battlefield or another player gains control of it.
    YouControlSource,
    /// "For as long as [that player] is the monarch" (rules 611.2b, 726.1):
    /// the player fixed as this resolves; over once they aren't, even if they
    /// become the monarch again.
    IsMonarch(PlayerRef),
    /// "For as long as [object] is [filter]" (rule 611.2b): "for as long as
    /// this artifact remains tapped", "for as long as you control this
    /// creature and this creature remains tapped", "for as long as that
    /// creature is enchanted". The first object `what` denotes as this
    /// resolves, judged now each time (never by last known information:
    /// once it leaves its zone it's a new object, 400.7, and the duration
    /// is over); the filter's references ("you", targets) are fixed as it
    /// resolves.
    Matches {
        what: Objects,
        filter: crate::target::ObjectFilter,
    },
    /// "Until end of turn, for as long as [object] is [filter]" (rules
    /// 611.2a-b): as `Matches`, and no longer than the turn.
    MatchesThisTurn {
        what: Objects,
        filter: crate::target::ObjectFilter,
    },
    /// "[It] doesn't untap during [its controller's / your / that player's]
    /// next untap step" (rules 502.3, 611.2a): through the next untap step
    /// of the player (fixed as this resolves); `None` is "its controller's":
    /// each affected object stays affected through the next untap step of
    /// whoever controls it then.
    ThroughNextUntapStep(Option<PlayerRef>),
    /// "[It] doesn't untap during [its controller's / your] next `steps`
    /// untap steps" (rules 502.3, 611.2a): `ThroughNextUntapStep` for that
    /// many of them.
    ThroughNextUntapSteps {
        whose: Option<PlayerRef>,
        steps: u32,
    },
    /// "Until [its controller's / your] next untap step" (rule 611.2a): until
    /// that player's next untap step begins (a skipped one doesn't count,
    /// 614.10a); `None` as for `ThroughNextUntapStep`.
    UntilNextUntapStep(Option<PlayerRef>),
    /// "Until your next upkeep" (rule 611.2a): until the controller's next
    /// upkeep step begins.
    UntilYourNextUpkeep,
    /// "Until the end of your next upkeep" (rule 611.2a): through the first
    /// upkeep step of the controller to begin after this resolves.
    UntilTheEndOfYourNextUpkeep,
    /// "Until the end of [player]'s next turn" (rules 611.2a, 514.2): through
    /// the first turn of that player (fixed as this resolves) to begin after
    /// this one.
    UntilTheEndOfNextTurnOf(PlayerRef),
    /// "This turn and next turn" (rule 611.2a): until the end of the next
    /// turn, whoever's it is.
    ThisTurnAndNextTurn,
    /// "Until a player casts [a creature spell]" (rule 611.2a).
    UntilAPlayerCasts(crate::target::ObjectFilter),
    /// "During [player]'s next turn" (rule 611.2a): the effect applies only
    /// during that player's next turn (not during this one), to its very
    /// end (724.1). Restrictions (`Effect::restrict`, "can't attack during
    /// its controller's next turn") and control of the player
    /// (`Effect::control_player`) use it.
    DuringNextTurn(PlayerRef),
    /// "During [player]'s next combat phase" (rules 611.2a, 500.8): the
    /// effect applies only once that player's next combat phase begins (a
    /// combat phase already under way doesn't count) and ends with it
    /// (511.2): restrictions ("attacks during its controller's next combat
    /// phase if able", 508.1d) and control of the player.
    DuringNextCombatPhase(PlayerRef),
    /// "[Each of those creatures attacks] that combat [if able]" after
    /// "there is an additional combat phase" (rules 611.2a, 500.8): the
    /// effect applies only during the combat phase added last (its own
    /// resolution's, as `DelayedAt::BeginningOfAddedCombat`), and ends with
    /// it (511.2), or with the turn if that phase never happens.
    DuringAddedCombatPhase,
    /// "Until [this] finishes resolving" (rule 611.2a).
    ThisResolution,
    /// "While that spell is resolving" (rule 611.2a), of the first object
    /// this denotes, a spell on the stack; never, if it leaves the stack
    /// some other way.
    WhileItResolves(Objects),
    /// "Until the next end step" (rules 611.2a, 513.1): until the next end
    /// step begins, whoever's turn it is in ("Shards you control become
    /// copies of it until the next end step").
    UntilTheNextEndStep,
    /// "For the rest of the game" (rule 611.2a: a stated duration that
    /// lasts until the game ends): "they can't gain life for the rest of the
    /// game" (`Effect::player_gets`).
    TheRestOfTheGame,
}

/// The kind of word a text-changing effect may replace (rule 612.2).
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
pub enum TextWordKind {
    /// Color words ("black" in "target black spell").
    Color,
    /// Basic land types ("swampwalk").
    BasicLandType,
}

/// A word a text-changing effect replaces (rule 612.2): a color word or a
/// basic land type.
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
pub enum TextWord {
    Color(crate::mana::Color),
    BasicLandType(String),
    /// A creature type (rule 205.3m), also where it names a token (612.2a).
    CreatureType(String),
}

impl TextWord {
    /// Every replacement of one color word with another, or one basic
    /// land type with another ("replace all instances of one color word
    /// with another or one basic land type with another").
    pub fn all_replacements() -> Vec<(TextWord, TextWord)> {
        let mut out = vec![];
        for f in crate::mana::Color::ALL {
            for t in crate::mana::Color::ALL {
                if f != t {
                    out.push((TextWord::Color(f), TextWord::Color(t)));
                }
            }
        }
        let lands = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
        for f in lands {
            for t in lands {
                if f != t {
                    out.push((
                        TextWord::BasicLandType(f.into()),
                        TextWord::BasicLandType(t.into()),
                    ));
                }
            }
        }
        out
    }

    /// Rule 612.2: the replacements of one kind of word only.
    pub fn replacements_of(kind: TextWordKind) -> Vec<(TextWord, TextWord)> {
        TextWord::all_replacements()
            .into_iter()
            .filter(|(from, _)| match kind {
                TextWordKind::Color => matches!(from, TextWord::Color(_)),
                TextWordKind::BasicLandType => matches!(from, TextWord::BasicLandType(_)),
            })
            .collect()
    }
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

/// What a mana ability produces (rule 106.1).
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
pub enum ManaProduce {
    /// "Add {R}{R}{R}{G}{G}{G}".
    Fixed(Vec<ManaType>),
    /// "Add one mana of any color" / "Add {B} or {R}": the activating
    /// player picks (`ManaSource::mana_choice`), `count` of that type.
    Choice { options: Vec<ManaType>, count: u32 },
    /// "Add one mana of the chosen color" (the source's as-enters choice,
    /// rule 607.2d, or the color an earlier `Effect::ChooseColor` of the
    /// same ability chose: "Choose a color. Target player adds three mana
    /// of the chosen color for each ..."), `count` of it (608.2h: computed
    /// as it resolves). Rule 605.2: with no color chosen it adds nothing,
    /// but it's still a mana ability; 607.5a: an undefined choice does
    /// nothing. (A plain number, as states saved before it was an `Amount`
    /// have it, still reads as `Fixed`.)
    ChosenColor {
        #[serde(deserialize_with = "amount_or_number")]
        count: Amount,
    },
    /// "Add {R} or one mana of the chosen color" (the source's as-enters
    /// choice, rule 607.2d): the activating player picks
    /// (`ManaSource::mana_choice`) among `options` and that color; with no
    /// color chosen (607.5a), among `options` alone.
    ChoiceOrChosenColor { options: Vec<ManaType> },
    /// "Add one mana of either of the circled colors" (rule 207.5; the
    /// source's `CardDefinition::circled_colors`): the activating player
    /// picks (`ManaSource::mana_choice`); with none circled (607.5a), it adds
    /// nothing.
    CircledColors,
    /// "Add one mana of this permanent's last noted type" (rule 607.2e):
    /// none if nothing was noted.
    NotedType,
    /// "Add this artifact's last noted type and amount of mana" (rule
    /// 607.2e): all the mana `Effect::NoteManaSpent` noted.
    NotedTypeAndAmount,
    /// "Add {G} for each charge counter on this enchantment" / "Choose a
    /// color. Add one mana of that color for each ...": `count` mana (rule
    /// 608.2h: computed as it resolves) of one type among `options`, the
    /// activating player's choice when there are several
    /// (`ManaSource::mana_choice`).
    ChoiceCounted {
        options: Vec<ManaType>,
        count: Amount,
    },
    /// "Add two mana of any one color and two mana of any other color"
    /// (rule 106.1a): for each count in turn, that much mana of one type
    /// among `options`, each type different from the ones chosen before;
    /// chosen as the effect resolves (608.2d), or for a mana ability named in
    /// the payment (`AdditionalCost::ManaCombination`), as it may be paying a
    /// cost.
    DifferentColors {
        options: Vec<ManaType>,
        counts: Vec<u32>,
    },
    /// "Add {G} for each Elf you control".
    Per {
        mana: ManaType,
        filter: ObjectFilter,
    },
    /// "Add one mana of any [color / type] that [a land an opponent
    /// controls] could produce" (rule 106.7): the activating player picks
    /// (`ManaSource::mana_choice`) among the types the permanents `of`
    /// denotes could produce: those matching a filter (`Matching`), or
    /// `PermanentsPaidForCost` ("the sacrificed land", as it last existed,
    /// 608.2h; "that land", untapped for the cost); if there are none, no
    /// mana (106.5).
    /// `count` of that type, computed as it resolves (default one: "add
    /// three mana of that type instead" is `Amount::IfElse`). Written with
    /// `ManaProduce::could_produce(..)` and `.with_count(..)`.
    CouldProduce {
        /// (Saved as `filter`, the filter alone, before it took `Objects`.)
        #[serde(alias = "filter", deserialize_with = "objects_or_filter")]
        of: Objects,
        colors_only: bool,
        #[serde(default = "Amount::one", skip_serializing_if = "Amount::is_one")]
        count: Amount,
    },
    /// "Add one mana of any type that land produced": in a triggered mana
    /// ability that triggers on a permanent being tapped for mana (rule
    /// 106.12a), one mana of a type the triggering ability produced.
    OneOfTypesProduced,
    /// "Add an additional one mana of any type that land produced for each
    /// ...": like `OneOfTypesProduced`, `count` mana, each of a type the
    /// triggering ability produced (Sasaya's Essence's ruling: "any
    /// combination of" them).
    AnyOfTypesProduced { count: Amount },
    /// "Add mana equal to [object]'s mana cost": the mana its symbols
    /// represent (see `Symbols`).
    ManaCostOf(Objects),
    /// "For each colored mana symbol in [object]'s mana cost, add one mana of
    /// that color" (rule 107.4): a monocolored hybrid symbol is one of its
    /// color, a Phyrexian one of its color; of a symbol that is two colors
    /// (107.4e), the player adding it chooses one.
    ColoredSymbolsOf(Objects),
    /// "Add N mana in any combination of colors" (rule 106.1a: the player
    /// adding it chooses the color of each; for a mana ability, as it's
    /// activated, 605.3b: `AdditionalCost::ManaCombination` in the payment;
    /// otherwise as it resolves, one at a time). `options` are the types
    /// each may be: the five colors, or those named ("any combination of
    /// {U} and/or {R}"). With `colors_of`, only the colors among the
    /// objects matching that filter ("in any combination of its colors",
    /// rules 105.1, 106.1a; none if they're colorless, 106.5), as the
    /// ability is activated or resolves.
    AnyCombination {
        count: Amount,
        #[serde(default = "five_colors")]
        options: Vec<ManaType>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        colors_of: Option<ObjectFilter>,
    },
    /// "For each color among [filter permanents], add one mana of that
    /// color" (rules 105.1, 106.1a): no choice; colorless isn't a color
    /// (105.2c).
    EachColorAmong(ObjectFilter),
    /// "Add one mana of any color in your commander's color identity"
    /// (rule 903.4f): that quality is undefined for a player without a
    /// commander, and that part of the ability does nothing. This engine
    /// plays no Commander games (903.3: no card is anyone's commander), so
    /// it adds no mana (the Command Tower and Arcane Signet rulings).
    CommanderColorIdentity,
    /// The mana these symbols represent: a colored or colorless symbol one
    /// mana of that type, a Phyrexian symbol one mana of its color (rule
    /// 106.9), a generic symbol that much colorless mana (106.10), X none;
    /// for a hybrid symbol the player adding it chooses one half (106.8).
    Symbols(Vec<crate::mana::ManaSymbol>),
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

/// Reads a saved `ManaProduce::CouldProduce`: the objects it is about, or
/// the filter alone.
fn objects_or_filter<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Objects, D::Error> {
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

/// Rule 106.1a: whether `mana` is what a `ManaProduce::DifferentColors` of
/// `options` and `counts` may add: each count of one type, no type twice.
pub(crate) fn is_of_different_colors(
    mana: &[ManaType],
    options: &[ManaType],
    counts: &[u32],
) -> bool {
    let mut chosen: std::collections::BTreeMap<ManaType, u32> = Default::default();
    for m in mana {
        *chosen.entry(*m).or_default() += 1;
    }
    let sorted = |mut counts: Vec<u32>| {
        counts.sort();
        counts
    };
    chosen.keys().all(|m| options.contains(m))
        && sorted(chosen.into_values().collect()) == sorted(counts.to_vec())
}

/// Rule 106.1a: every combination of mana a `ManaProduce::DifferentColors` of
/// `options` and `counts` may add.
pub(crate) fn different_colors(options: &[ManaType], counts: &[u32]) -> Vec<Vec<ManaType>> {
    let Some((first, rest)) = counts.split_first() else {
        return vec![vec![]];
    };
    let mut ways: Vec<Vec<ManaType>> = vec![];
    for m in options {
        let others: Vec<ManaType> = options.iter().copied().filter(|o| o != m).collect();
        for way in different_colors(&others, rest) {
            let mut mana = vec![*m; *first as usize];
            mana.extend(way);
            mana.sort();
            if !ways.contains(&mana) {
                ways.push(mana);
            }
        }
    }
    ways
}

/// Rule 106.1a: the five colors of mana (`ManaProduce::AnyCombination`'s
/// default choices).
fn five_colors() -> Vec<ManaType> {
    crate::mana::Color::ALL
        .iter()
        .map(|c| ManaType::from_color(*c))
        .collect()
}

impl ManaProduce {
    /// "Add one mana of any [color / type] that [filter] could produce"
    /// (rule 106.7).
    pub fn could_produce(filter: ObjectFilter, colors_only: bool) -> ManaProduce {
        ManaProduce::could_produce_of(Objects::Matching(filter), colors_only)
    }
    /// "Add one mana of any [color / type] that [these objects] could
    /// produce" (rule 106.7).
    pub fn could_produce_of(of: Objects, colors_only: bool) -> ManaProduce {
        ManaProduce::CouldProduce {
            of,
            colors_only,
            count: Amount::one(),
        }
    }
    /// That many mana of the chosen type instead of one (`CouldProduce`).
    pub fn with_count(self, count: Amount) -> ManaProduce {
        match self {
            ManaProduce::CouldProduce {
                of, colors_only, ..
            } => ManaProduce::CouldProduce {
                of,
                colors_only,
                count,
            },
            other => panic!("with_count on {other:?}"),
        }
    }
    /// "Add N mana in any combination of colors" (rule 106.1a).
    pub fn any_combination(count: Amount) -> ManaProduce {
        ManaProduce::AnyCombination {
            count,
            options: five_colors(),
            colors_of: None,
        }
    }

    /// "Add N mana in any combination of [these types]" ("{U} and/or
    /// {R}", rule 106.1a).
    pub fn any_combination_of(count: Amount, options: Vec<ManaType>) -> ManaProduce {
        ManaProduce::AnyCombination {
            count,
            options,
            colors_of: None,
        }
    }

    /// "Add N mana in any combination of its colors" (rules 105.1, 106.1a):
    /// the colors among the objects matching `of`.
    pub fn any_combination_of_colors_of(count: Amount, of: ObjectFilter) -> ManaProduce {
        ManaProduce::AnyCombination {
            count,
            options: five_colors(),
            colors_of: Some(of),
        }
    }
}

/// Which abilities of other objects an effect copies as it begins
/// (`CharacteristicChanges::add_abilities_of`; rules 611.2c, 613.1f): each
/// instance of `keywords`, with `landwalk` every landwalk ability
/// (702.14c), and with `protection` every protection ability (702.16a)
/// that an object matching `from` has.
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
pub struct AbilitiesOf {
    pub from: ObjectFilter,
    pub keywords: Vec<crate::ability::Keyword>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub landwalk: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub protection: bool,
}

/// Changes to an object's characteristics made by a continuous effect,
/// applied in layer order (rule 613.1): types (layer 4), color (layer 5),
/// abilities (layer 6), base power/toughness (layer 7b).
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
pub struct CharacteristicChanges {
    /// "Is a [type] ... and loses all other card types" (613.1d).
    pub set_types: Option<Vec<crate::card::CardType>>,
    /// "Is a [type] in addition to its other types".
    pub add_types: Vec<crate::card::CardType>,
    /// "Isn't a [type]" (rule 613.1d): it loses these card types, keeping
    /// its other types (and, 205.1a, only the subtypes of those: impending's
    /// "it's not a creature", 702.176a). Applied after the types set or added in the
    /// same effect.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lose_types: Vec<crate::card::CardType>,
    /// "Is the chosen type in addition to its other types" (the source's
    /// as-enters creature-type choice; for a resolving effect, the type
    /// chosen as it resolved, fixed then, 611.2c: "becomes the basic land
    /// type of your choice in addition to its other types", 305.7).
    pub add_chosen_type: bool,
    pub set_subtypes: Option<Vec<String>>,
    pub add_subtypes: Vec<String>,
    /// "Has the creature types of [those]" in addition to its own (rules
    /// 205.3m, 613.1d), read as the layers apply, with the source of the
    /// static ability as "this". Only for a static ability.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_creature_types_of: Option<Box<crate::target::ObjectFilter>>,
    /// "Is no longer a [subtype]" / "that's no longer an Equipment" (rules
    /// 205.1a, 613.1d): it loses these subtypes, whatever kind they are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lose_subtypes: Vec<String>,
    /// "Is all creature types" / "gains all creature types" (rules 205.3m,
    /// 613.1d): it's every creature type in addition to its other types.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub all_creature_types: bool,
    /// "Loses all creature types" (rules 205.3m, 613.1d): it has no creature
    /// type, changeling's included (applied after it, 613.3).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lose_all_creature_types: bool,
    /// "Becomes a [type]", losing all its subtypes, before `set_subtypes`
    /// (rule 205.1a): they don't come back if it's given a card type again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lose_all_subtypes: bool,
    /// "Loses all land types" (rule 613.1d): it has no land type (its other
    /// subtypes stay, 205.1a).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lose_all_land_types: bool,
    /// "Is the chosen type" (rules 305.7, 205.1a): its land types are set to
    /// the basic land type chosen for the source (as it entered, 614.12a,
    /// or, for a resolving effect, as it resolved, 608.2d: fixed then,
    /// 611.2c), so it loses its old land types and its rules-text
    /// abilities and has the new type's mana ability. A creature type
    /// chosen replaces its creature types instead (205.1a). None chosen: no
    /// change.
    #[serde(
        default,
        alias = "set_chosen_land_type",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub set_chosen_type: bool,
    /// The same with the second type chosen ("basic lands of the first
    /// chosen type are the second chosen type").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub set_second_chosen_type: bool,
    /// "Is [legendary] in addition to its other types" (rules 205.4b,
    /// 613.1d: a supertype is gained without changing its card types or
    /// subtypes, and it keeps its other supertypes).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add_supertypes: Vec<crate::card::Supertype>,
    /// "Isn't [snow]" / "isn't legendary" (rules 205.4, 613.1d: a
    /// supertype is lost without changing its card types, subtypes or
    /// other supertypes). Applied after `add_supertypes` of the same
    /// effect.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lose_supertypes: Vec<crate::card::Supertype>,
    /// "Is [colors]" / "is colorless" (rules 105.3, 613.1e).
    pub set_colors: Option<Vec<crate::mana::Color>>,
    /// "Is [color] in addition to its other colors" (613.1e).
    #[serde(default)]
    pub add_colors: Vec<crate::mana::Color>,
    /// "Is the chosen color" / "becomes that color" (rules 105.3, 613.1e):
    /// the new color replaces the old ones. For a static ability, the
    /// source's chosen color (607.2d; none chosen, no change); for an
    /// effect of a resolving spell or ability, fixed as it's created (rule
    /// 611.2c): the color of the mana it added, if it added colored mana
    /// ("add one mana of any color; this becomes that color"), otherwise
    /// the source's chosen color (`Effect::ChooseColor`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub set_chosen_color: bool,
    /// "Is the chosen color in addition to its other colors" (rules 105.3,
    /// 613.1e): as `set_chosen_color`, but the chosen color is added to the
    /// object's colors instead of replacing them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub add_chosen_color: bool,
    /// "Loses all abilities" (613.1f; 113.10b: every instance of each).
    pub lose_all_abilities: bool,
    /// With `lose_all_abilities`: "loses all abilities except mana
    /// abilities" (rules 613.1f, 605.1a): its mana abilities stay.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub keep_mana_abilities: bool,
    /// "Gains [ability]" (rule 113.10).
    pub add_abilities: Vec<crate::ability::Ability>,
    /// "Gain [keyword] until end of turn if [a matching object] has
    /// [it]": the abilities the matching objects have as the resolving
    /// effect begins (rules 611.2c, 613.1f), added to `add_abilities` then.
    /// Only for an effect a spell or ability creates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_abilities_of: Option<AbilitiesOf>,
    /// "Loses [keyword]" (rules 613.1f, 113.10b: every instance of it).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lose_keywords: Vec<crate::ability::Keyword>,
    /// "Loses this ability" (rule 113.10b): the activated ability whose
    /// resolution creates the effect, added to `lose_abilities` then.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lose_this_ability: bool,
    /// "Loses all landwalk abilities", "loses flanking": every ability of
    /// these keywords (rules 613.1f, 113.10b, 702.1), for keywords that
    /// aren't a `Keyword`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lose_keyword_abilities: Vec<crate::ability::KeywordAbility>,
    /// "Gains landwalk of each of [those lands'] land types" (rules
    /// 702.14a, 205.3i): a landwalk ability for each land type they have,
    /// or last had (608.2h), added to `add_abilities` as the effect begins
    /// (611.2c). Only for an effect a spell or ability creates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_landwalk_of: Option<Box<Objects>>,
    /// "Loses '[ability]'" (rules 613.1f, 113.10b: every instance of it, an
    /// instance another effect gave it included). An ability gained later
    /// than the effect stays (613.7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lose_abilities: Vec<crate::ability::Ability>,
    /// "Loses protection from [color]" (rules 613.1f, 113.10b, 702.16h):
    /// every protection from one of these colors, by itself or as one of
    /// the colors of "protection from each color"; its protections from
    /// other colors and other qualities stay.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lose_protection_from: Vec<crate::mana::Color>,
    /// "With base power and toughness N/N" (613.4b).
    pub set_base_pt: Option<(i32, i32)>,
    /// Sets only the base power, or only the base toughness (613.4b; an
    /// exchanged value, 701.12g).
    #[serde(default)]
    pub set_base_power: Option<i32>,
    #[serde(default)]
    pub set_base_toughness: Option<i32>,
    /// "With power and toughness each equal to the number of [kind]
    /// counters on it" (613.4b), for each affected object.
    #[serde(default)]
    pub base_pt_from_counters: Option<crate::object::CounterKind>,
    /// "With base power and base toughness each equal to its mana value"
    /// (rule 613.4b): amounts computed for each affected object
    /// (`Objects::Affected`): all along for a static ability's effect
    /// (611.3a), once as it's created for a resolving one's (611.2d).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_base_pt_amounts: Option<(Amount, Amount)>,
    /// "Named [name]": the name is set alongside the type changes (rule
    /// 612.8: it has only that name).
    pub set_name: Option<String>,
    /// "Its name is the chosen name" (rule 612.8): the last name chosen for
    /// the source of the static ability (607.2d), or as a resolving effect
    /// creates this, fixed then (611.2c). None chosen: no change.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub set_chosen_name: bool,
    /// "Has all names of nonlegendary creature cards in addition to its
    /// name" (rule 201.2a), applied with the type changes, as `set_name` is;
    /// after the name set in the same effect.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub all_nonlegendary_creature_names: bool,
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

/// The rest of an effect that lets a card be played (rules 400.7h-i: it
/// applies to the spell or permanent the card becomes).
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
pub struct PlayTerms {
    /// The player who may play it; `None` is the effect's controller.
    pub player: Option<PlayerRef>,
    /// "Mana of any type can be spent to cast that spell" (609.4b).
    pub any_mana: bool,
    /// "You may spend mana as though it were mana of any color to cast that
    /// spell" (609.4b): it doesn't pay for {C} (107.4c), unlike `any_mana`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_color: bool,
    /// "You may spend colorless mana as though it were mana of any color to
    /// cast that spell" (609.4b).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub colorless_as_any_color: bool,
    /// "Each spell cast this way costs {N} more to cast" (601.2f).
    pub extra_generic: u32,
    /// "If that spell doesn't target [filter], it costs {N} more to cast
    /// this way" (rules 601.2c, 601.2f): `extra_generic` applies only when
    /// none of the spell's chosen targets is an object matching this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra_generic_unless_targets: Option<ObjectFilter>,
    /// "Spells cast this way cost {N} less" (rules 601.2f, 118.7a), computed
    /// as the permission is given; "that spell has undaunted" (702.125a) is
    /// N the number of opponents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub less: Option<Amount>,
    /// "Each land played this way enters tapped" (614.1c).
    pub lands_enter_tapped: bool,
    /// "If you do, it enters tapped" (rules 614.1c, 400.7h-i): the
    /// permanent the card becomes, as a land played or a permanent spell
    /// cast this way, enters tapped.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub permanents_enter_tapped: bool,
    /// "If that spell would be put into a graveyard, exile it instead"
    /// (614.1a, 400.7h).
    #[serde(default)]
    pub exiled_instead_of_graveyard: bool,
    /// "If you cast a spell this way, pay life equal to its mana value
    /// rather than pay its mana cost" (rule 118.9: an alternative cost the
    /// effect requires, 118.9b): cast with `AlternativeCost::LifeEqualToManaValue`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub life_for_mana_value: bool,
    /// "You may cast it by waterbending {X} rather than paying its mana
    /// cost, where X is its mana value" (rules 118.9b, 701.67a): cast with
    /// `AlternativeCost::WaterbendManaValue`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub waterbend_for_mana_value: bool,
    /// "You may play it if [condition]" (rule 601.3: the permission applies
    /// only while the condition holds, judged for the player who may play
    /// it, e.g. "if you control a Kavu").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<Condition>,
    /// "You may play a card exiled with [this]" (`Some(1)`) / "you may play
    /// up to two of those cards" (`Some(2)`) (rule 601.3): any N of the
    /// cards, each chosen as it's played; playing the Nth uses the
    /// permission up for all of them (`PlayPermission::group`). Saved
    /// before "up to N" as `"only_one": true`, which still loads.
    #[serde(
        default,
        alias = "only_one",
        deserialize_with = "up_to_or_saved_only_one_flag",
        skip_serializing_if = "Option::is_none"
    )]
    pub up_to: Option<u32>,
    /// "If that spell would be put into a graveyard, put it on the bottom
    /// of its owner's library instead" (614.1a, 400.7h).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub library_bottom_instead_of_graveyard: bool,
    /// "You may cast an instant or sorcery spell from among them" (rule
    /// 601.3): only a spell matching this, judged as proposed (an Adventure
    /// by its inset spell, 716.3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spells: Option<ObjectFilter>,
    /// "For each nonland card type, you may cast a spell of that type from
    /// among them" (rule 601.3): these types, one spell for each. A spell of
    /// several of them (judged as proposed) counts as the one its caster
    /// names (`CastSpell::permanent_type`). Only for spells (`cast_only`);
    /// `up_to` isn't used with it. Empty: no such limit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub one_of_each_type: Vec<crate::card::CardType>,
}

/// How long a permission to play a card from an unusual zone lasts.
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
pub enum PlayUntil {
    EndOfTurn,
    /// "Until the end of your next turn."
    EndOfYourNextTurn,
    /// "During your next turn, you may play [it]" (rule 611.2a): only during
    /// the next turn of the effect's controller to begin after it resolves,
    /// not before, whoever's turn it resolves in.
    DuringYourNextTurn,
    /// "For as long as it remains exiled": the card becomes a new object
    /// when it leaves (400.7), so the permission lasts while it doesn't.
    WhileExiled,
    /// "For as long as you control [this permanent]" (rule 611.2b): until
    /// the source leaves the battlefield or its controller changes (and
    /// while the card stays where it is, 400.7).
    WhileYouControlSource,
    /// "For as long as [this permanent] remains on the battlefield" (rule
    /// 611.2b): until the source leaves the battlefield (400.7: even if it
    /// returns), whoever controls it (and while the card stays where it
    /// is).
    WhileSourceOnBattlefield,
    /// "Until you exile another card with [this permanent]" (rules 611.2a,
    /// 607.2a): until the source's linked ability exiles another card with
    /// it.
    UntilSourceExilesAnother,
    /// "Until your next end step" (rule 611.2a: it lasts as stated): it
    /// ends as the next end step of the effect's controller begins ("your"
    /// is the controller's, whoever may play the card: "until your next
    /// end step, each player may play the card they exiled this way").
    YourNextEndStep,
    /// "Until that player's next end step, they may play [it]" (rule
    /// 611.2a): it ends as the next end step of the player who may play it
    /// begins.
    ThatPlayersNextEndStep,
    /// "Until the beginning of your next upkeep" (rule 611.2a): it ends as
    /// the next upkeep step of the player who may play it begins.
    YourNextUpkeep,
    /// "Until your next turn" (rules 611.2a, 500.4): it ends as the next
    /// turn of the effect's controller begins ("your" is the controller's,
    /// whoever may play the card: "until your next turn, players may play
    /// cards they exiled this way").
    YourNextTurn,
    /// "Until end of combat on your next turn" (rules 611.2a, 511.2): it
    /// ends as the combat phase of the next turn of the effect's controller
    /// ends, or with that turn if it has none.
    EndOfCombatOnYourNextTurn,
}

/// Which cards an effect looks at or reveals.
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
pub enum CardSource {
    /// The top N cards of the chooser's library (looked at, rule 401.5).
    TopOfLibrary(u32),
    /// The top X cards, X computed ("the top X cards of your library").
    TopOfLibraryAmount(Amount),
    /// The chooser's whole library (a search, rule 701.23a).
    Library,
    /// The referenced player's hand, revealed (rule 701.20a).
    HandOf(PlayerRef),
    /// The chooser's graveyard.
    Graveyard,
    /// The chooser's hand and graveyard ("from your hand or graveyard").
    HandAndGraveyard,
    /// Another player's whole library ("search target opponent's library").
    LibraryOf(PlayerRef),
    /// The top N cards of another player's library.
    TopOfLibraryOf { of: PlayerRef, count: u32 },
    /// The referenced player's graveyard.
    GraveyardOf(PlayerRef),
    /// Every permanent the referenced player controls ("separate all
    /// permanents target player controls into two piles"; rule 700.3c:
    /// objects grouped into piles don't leave their zone).
    PermanentsOf(PlayerRef),
    /// Every object matching the filter, wherever it is ("separate all
    /// creature cards in your graveyard into two piles", "all nontoken lands
    /// they control"; rule 700.3c).
    Matching(ObjectFilter),
    /// "From among the cards milled / discarded / exiled this way": the
    /// cards the previous instruction moved, wherever they are now, as long
    /// as that zone is public (rules 701.17c, 400.7j: a replacement effect
    /// may have put a milled card into exile instead, 614.1a). Pair it with
    /// a filter of `FilterZone::Any`.
    LastMoved,
    /// "From among them": those objects, wherever they are now, as long as
    /// that zone is public (rules 701.17c, 400.7j: a replacement effect may
    /// have put a milled card into exile instead, 614.1a). Pair it with a
    /// filter of `FilterZone::Any`.
    Those(Objects),
    /// Several of these searched together (rule 701.23a: "search target
    /// opponent's graveyard, hand, and library"): all their cards. A search
    /// that includes a library shuffles only the libraries searched
    /// (`RestDestination::ShuffleLibrary`). "Search [A] and/or [B]" is a
    /// choice of which to search (`Effect::search_and_or`).
    Several(Vec<CardSource>),
}

impl CardSource {
    /// Whether looking at these cards searches a library (rule 701.23a;
    /// looking at its top cards isn't a search, 401.5).
    pub fn searches_library(&self) -> bool {
        match self {
            CardSource::Library | CardSource::LibraryOf(_) => true,
            CardSource::Several(parts) => parts.iter().any(CardSource::searches_library),
            _ => false,
        }
    }
}

/// Where a countered spell's card goes instead of its owner's graveyard
/// (`Effect::CounterInstead`, rules 701.6a, 614.1a).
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
pub enum CounteredDestination {
    /// "Put it on top of its owner's library."
    TopOfLibrary,
    /// "Put it on the bottom of its owner's library" ("your choice of the
    /// top or bottom" is an `Effect::ChoiceOf` the two).
    BottomOfLibrary,
    /// "Put that card onto the battlefield under your control" (the
    /// countering spell's controller).
    BattlefieldUnderYourControl,
    /// "Exile it."
    Exile,
    /// "Put it into its owner's hand."
    OwnersHand,
}

/// Where chosen cards go.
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
pub enum CardDestination {
    /// The chooser's hand (for a revealed hand the card is already there).
    /// Rule 121.5: a card put into a hand this way isn't drawn.
    Hand,
    Battlefield,
    BattlefieldTapped,
    /// Its owner's graveyard (a discard when chosen from a hand, rule 701.9a).
    Graveyard,
    Exile,
    TopOfLibrary,
    /// Exile it "with" the source (linked abilities, rule 607.2).
    ExileWithSource,
    /// Exiled face down (rule 406.3).
    ExileFaceDown,
    /// "Turn [it] face up" where it is: a card exiled face down (rule
    /// 406.3) becomes face up, the same object, with its characteristics
    /// again, and every player may see it; any other card stays as it is.
    /// "Turn a pile of your choice face up" is `Effect::ChoosePile` with
    /// this for the chosen pile and `Stay` for the other.
    FaceUp,
    /// Rule 702.75a (hideaway): exiled face down "with" the source (607.2a,
    /// for its linked ability, `Objects::ExiledWithThis`), gaining "The
    /// player who controls the permanent that exiled this card may look at
    /// this card in the exile zone" (`GameObject::hidden_away`).
    Hideaway,
    /// Onto the battlefield face down under the chooser's control:
    /// manifested or cloaked (rules 701.40a, 701.58a;
    /// `Effect::PutOntoBattlefieldFaceDown`).
    BattlefieldFaceDown(crate::mechanics::face_down::FaceDown),
    /// Onto the battlefield attached to the source ("attached to [this]",
    /// rules 303.4i / 301.5e when that isn't possible).
    BattlefieldAttachedToSource,
    /// On the bottom of its owner's library; several cards put there
    /// together (a pile, `Effect::SeparatePiles` / `ChoosePile`) go in the
    /// order their owner chooses (rule 401.4: "in any order",
    /// `EffectChoice::OrderCards`).
    BottomOfLibraryAnyOrder,
    /// The chosen cards stay where they are (revealed; rule 701.20b:
    /// revealing doesn't move a card), as the
    /// result (`Objects::named`: "the cards revealed this way") for the
    /// instructions that follow, which say where each goes.
    Stay,
}

impl CardDestination {
    /// The hand (a serde default).
    pub fn hand() -> CardDestination {
        CardDestination::Hand
    }
}

/// Where the unchosen looked-at cards go.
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
pub enum RestDestination {
    /// They weren't moved (a search: the library is shuffled, 701.24a).
    ShuffleLibrary,
    /// Stay where they are (a revealed hand; rule 701.20b: revealing
    /// doesn't move a card).
    Stay,
    BottomOfLibraryRandomOrder,
    Graveyard,
    /// "Exile the rest" (rule 406.1); a library searched isn't shuffled.
    Exile,
    /// On the bottom of the library in any order (rule 401.4: the player
    /// following the instruction orders them, `EffectChoice::OrderCards`).
    BottomOfLibraryAnyOrder,
    /// "Put the rest into your hand" (rule 608.2c): into their owner's
    /// hand.
    Hand,
}

impl Effect {
    /// The mana this effect adds, if it adds any: the effect itself or the
    /// first instruction of a sequence that does ("Add one mana of any
    /// color. Draw a card.").
    pub fn mana_produced(&self) -> Option<&ManaProduce> {
        match self {
            Effect::ProduceMana { mana, .. } => Some(mana),
            Effect::Sequence(effects) => effects.iter().find_map(Effect::mana_produced),
            // "That player adds ..." (rule 106.4).
            Effect::ForEachPlayer { effect, .. } => effect.mana_produced(),
            // "Add ... unless any player pays ..." (rule 118.12a).
            Effect::AnyPlayerMayPay {
                then, otherwise, ..
            } => then.iter().chain(otherwise).find_map(|e| e.mana_produced()),
            _ => None,
        }
    }

    /// "Copy that spell for each other permanent or player it could
    /// target" (rule 707.10d): the spell is the target at `target`.
    pub fn copy_spell_for_each_other_target(target: impl Into<Objects>) -> Effect {
        Effect::CopySpellForEachOtherTarget {
            target: target.into(),
            among: None,
            copier: PlayerRef::Controller,
            stage: CopyStage::Begins,
        }
    }

    /// "Copy that ability for each other permanent or player it could
    /// target" (rule 707.10d), of the activated or triggered ability on the
    /// stack `ability` is (as `Objects::Triggering`, the one that targeted
    /// this).
    pub fn copy_ability_for_each_other_target(ability: impl Into<Objects>) -> Effect {
        Effect::copy_spell_for_each_other_target(ability)
    }

    /// On `copy_spell_for_each_other_target`: only for each other object
    /// matching `filter` (rule 707.10d: "for each other creature they
    /// control that the spell could target").
    pub fn among(mut self, filter: ObjectFilter) -> Effect {
        if let Effect::CopySpellForEachOtherTarget { among, .. } = &mut self {
            *among = Some(filter);
        }
        self
    }

    /// On `copy_spell_for_each_other_target`: `player` copies the spell and
    /// controls the copies (rule 707.10c: "that player copies that spell").
    pub fn copied_by(mut self, player: PlayerRef) -> Effect {
        if let Effect::CopySpellForEachOtherTarget { copier, .. } = &mut self {
            *copier = player;
        }
        self
    }

    /// Names what this instruction does, for later text to refer to:
    /// `Objects::Called(name)` is what it moved, created, chose or damaged
    /// ("that creature"), `Amount::Called(name)` how many or how much ("that
    /// many").
    pub fn named(self, name: impl Into<Name>) -> Effect {
        Effect::Sequence(vec![Effect::StartNaming, self, Effect::Name(name.into())])
    }

    /// Names what this instruction does with what already has that name, for
    /// several choices acted on together ("choose a creature, an artifact,
    /// and a land, then sacrifice them").
    pub fn joining(self, name: impl Into<Name>) -> Effect {
        Effect::Sequence(vec![
            Effect::StartNaming,
            self,
            Effect::JoinName(name.into()),
        ])
    }

    /// Gives the objects `what` denotes now that name, for later text to
    /// refer to ("those creatures", rule 608.2c), when no instruction moved
    /// or chose them.
    pub fn call(name: impl Into<Name>, what: Objects) -> Effect {
        Effect::Call {
            name: name.into(),
            what,
        }
    }

    /// Gives `amount`, as it is now, that name (`Effect::CallAmount`).
    pub fn call_amount(name: impl Into<Name>, amount: Amount) -> Effect {
        Effect::CallAmount {
            name: name.into(),
            amount,
        }
    }

    pub fn seq(effects: Vec<Effect>) -> Effect {
        Effect::Sequence(effects)
    }

    /// This, as an option of a choice, in the card's words for it (rule
    /// 608.2d: "Land", "Nonland").
    pub fn worded(self, text: &str) -> Effect {
        Effect::Worded {
            text: text.to_string(),
            effect: Box::new(self),
        }
    }

    /// "Sacrifice [these]" (rule 701.21a): the controller of the spell or
    /// ability sacrifices the ones they control.
    pub fn sacrifice(what: Objects) -> Effect {
        Effect::Sacrifice {
            what,
            player: Some(PlayerRef::Controller),
        }
    }

    /// "[Player] sacrifices [these]" (rule 701.21a): each player `player`
    /// denotes sacrifices the ones they control.
    pub fn sacrifice_by(what: Objects, player: PlayerRef) -> Effect {
        Effect::Sacrifice {
            what,
            player: Some(player),
        }
    }

    /// "Its controller sacrifices it" (rule 701.21a): each is sacrificed by
    /// whoever controls it.
    pub fn its_controller_sacrifices(what: Objects) -> Effect {
        Effect::Sacrifice { what, player: None }
    }

    /// "For each [permanent matching `filter`], its controller sacrifices
    /// it unless they pay `life` life": starting with the active player,
    /// each player chooses which of theirs to pay for (rule 101.4), as many
    /// as their life pays for (119.4: paying life needs that much; any
    /// number when it's 0); then each pays that life for those (119.4:
    /// paying life is losing it) and the others are sacrificed at the
    /// same time (701.21a). `life` is evaluated as each part runs.
    pub fn sacrifice_each_unless_pay_life(filter: ObjectFilter, life: Amount) -> Effect {
        let theirs = filter.clone().controlled_by_that_player();
        let affordable = Amount::IfElse {
            condition: Box::new(Condition::AmountAtLeast {
                amount: life.clone(),
                n: 1,
            }),
            then: Box::new(Amount::Quotient {
                of: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                by: Box::new(life.clone()),
                round_up: false,
            }),
            otherwise: Box::new(Amount::Fixed(i32::MAX)),
        };
        let paid_for = Amount::Aggregate {
            over: Objects::Matching(theirs.clone().among(Objects::named("paid for"))),
            what: Aggregate::Count,
        };
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: theirs,
                    count: affordable,
                    add_to_chosen: true,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }),
            }
            .named("paid for"),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::LoseLife {
                    player: PlayerRef::ThatPlayer,
                    amount: Amount::Product(Box::new(life), Box::new(paid_for)),
                }),
            },
            Effect::its_controller_sacrifices(Objects::Matching(
                filter.other_than(Objects::named("paid for")),
            )),
        ])
    }

    /// "Copy target spell. You may choose new targets for the copy" (rules
    /// 707.10, 707.10c), once; `.times(..)` and `.copy_except(..)` adjust it.
    pub fn copy_spell(target: impl Into<Objects>) -> Effect {
        Effect::copy_spells(target.into())
    }

    /// "Copy each of those spells. You may choose new targets for the
    /// copies" (rules 707.10, 707.10c): each spell `spells` denotes, once;
    /// `.times(..)` and `.copy_except(..)` adjust it.
    pub fn copy_spells(spells: Objects) -> Effect {
        Effect::CopySpell {
            spells,
            count: Amount::Fixed(1),
            except: Default::default(),
            copy_targets: CopyTargets::MayChooseNew,
            copier: PlayerRef::Controller,
            stage: CopyStage::Begins,
        }
    }

    /// "Change the target of target spell" (rule 115.7a).
    pub fn change_target(target: usize) -> Effect {
        Effect::ChangeTargetOfTarget {
            target,
            new_target: None,
        }
    }

    /// "Change the target of target spell. The new target must be
    /// [something]" (rule 115.7a).
    pub fn change_target_to(target: usize, new: crate::target::TargetFilter) -> Effect {
        Effect::ChangeTargetOfTarget {
            target,
            new_target: Some(Box::new(new)),
        }
    }

    /// "Then [player] may [pay cost]. If the player does, they may copy
    /// this spell and may choose a new target for that copy" (rules 118.12,
    /// 707.10c).
    pub fn may_pay_to_copy_this_spell(player: PlayerRef, cost: ResolutionCost) -> Effect {
        Effect::PayOrElse {
            payer: player,
            cost,
            then: Some(Box::new(Effect::may_copy_this_spell(player))),
            otherwise: None,
        }
    }
    /// "[Player] guesses whether [so]" (rule 608.2d), then `wrong` if they
    /// guessed wrong, else `right`.
    pub fn guesses(player: PlayerRef, so: Condition, wrong: Effect, right: Effect) -> Effect {
        Self::guesses_about(player, None, so, wrong, right)
    }

    /// "[Player] guesses whether [the first object `what` denotes] is
    /// [kind]" (rule 608.2d), then `wrong` or `right`; with no such object
    /// they guessed wrong.
    pub fn guesses_kind(
        player: PlayerRef,
        what: Objects,
        kind: ObjectFilter,
        wrong: Effect,
        right: Effect,
    ) -> Effect {
        let exists = Condition::Matches {
            what: what.clone(),
            filter: ObjectFilter::in_zone(crate::target::FilterZone::Any),
        };
        let right = Effect::if_else(exists, right, wrong.clone());
        let so = Condition::Matches {
            what,
            filter: kind.clone(),
        };
        Self::guesses_about(player, Some(Box::new(kind)), so, wrong, right)
    }

    fn guesses_about(
        player: PlayerRef,
        about: Option<Box<ObjectFilter>>,
        so: Condition,
        wrong: Effect,
        right: Effect,
    ) -> Effect {
        let guess = |yes, then: &Effect, otherwise: &Effect| Effect::Guess {
            yes,
            about: about.clone(),
            then: Box::new(Effect::if_else(so.clone(), then.clone(), otherwise.clone())),
        };
        Effect::ChosenBy {
            chooser: player,
            effect: Box::new(Effect::ChoiceOf(vec![
                guess(true, &right, &wrong),
                guess(false, &wrong, &right),
            ])),
        }
    }

    /// "Each [player] secretly chooses a number", `min` or more. "Then those
    /// numbers are revealed" (rules 608.2d, 101.4).
    pub fn secretly_choose_numbers(players: PlayerRef, min: u32) -> Effect {
        Effect::SecretlyChooseNumbers {
            players,
            min,
            max: None,
            not_chosen_before: false,
            guess: None,
            asked: 0,
        }
    }

    /// "Secretly choose a number between `min` and `max` that hasn't been
    /// chosen. If you do, [player] guesses which number you chose, then you
    /// reveal the number you chose" (rules 608.2d, 607.2d), then `wrong` if
    /// they guessed wrong, else `right`.
    pub fn guess_a_secret_number(
        (min, max): (u32, u32),
        by: PlayerRef,
        wrong: Effect,
        right: Effect,
    ) -> Effect {
        Effect::SecretlyChooseNumbers {
            players: PlayerRef::Controller,
            min,
            max: Some(Amount::Fixed(max as i32)),
            not_chosen_before: true,
            guess: Some(Box::new(NumberGuess { by, right, wrong })),
            asked: 0,
        }
    }

    /// "Each [player] may [do this]" (`choice` an `Optional`) or "each
    /// [player] chooses [A] or [B]" (a `ChoiceOf`), rule 101.4: each player,
    /// in turn order, makes the choice, knowing the earlier ones (101.4b);
    /// only once all have chosen is anything done, for each of them with
    /// `PlayerRef::ThatPlayer` bound. So a player who may draw a card doesn't
    /// see it before the others decide.
    pub fn each_chooses(players: PlayerRef, choice: Effect) -> Effect {
        let later = |e: Effect| Effect::OnceAllHaveChosen(Box::new(e));
        let choice = match choice {
            Effect::Optional { effect } => Effect::Optional {
                effect: Box::new(later(*effect)),
            },
            Effect::ChoiceOf(options) => Effect::ChoiceOf(options.into_iter().map(later).collect()),
            other => later(other),
        };
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(choice),
                }),
            },
            Effect::WhatTheyChose(vec![]),
        ])
    }

    /// "[Player] may copy this spell and may choose a new target for that
    /// copy" (rules 608.2d, 707.10c).
    pub fn may_copy_this_spell(player: PlayerRef) -> Effect {
        Effect::ChosenBy {
            chooser: player,
            effect: Box::new(Effect::Optional {
                effect: Box::new(Effect::CopySpellBy {
                    spell: Objects::This,
                    copier: player,
                }),
            }),
        }
    }

    /// "Copy that spell" with nothing said about targets (rule 707.10): the
    /// copy keeps the original's targets.
    pub fn copy_spell_same_targets(target: impl Into<Objects>) -> Effect {
        Effect::CopySpell {
            spells: target.into(),
            count: Amount::Fixed(1),
            except: Default::default(),
            copy_targets: CopyTargets::Same,
            copier: PlayerRef::Controller,
            stage: CopyStage::Begins,
        }
    }

    /// "Copy that spell. The copy targets [object]" (rule 707.10e).
    pub fn copy_spell_targeting(target: impl Into<Objects>, to: Objects) -> Effect {
        Effect::CopySpell {
            spells: target.into(),
            count: Amount::Fixed(1),
            except: Default::default(),
            copy_targets: CopyTargets::Become(to),
            copier: PlayerRef::Controller,
            stage: CopyStage::Begins,
        }
    }

    /// This spell copy made `count` times ("copy it twice", "copy it X
    /// times"). Only for an `Effect::CopySpell`.
    pub fn times(self, count: impl Into<Amount>) -> Effect {
        match self {
            Effect::CopySpell {
                spells,
                except,
                copy_targets,
                copier,
                stage,
                ..
            } => Effect::CopySpell {
                spells,
                count: count.into(),
                except,
                copy_targets,
                copier,
                stage,
            },
            other => other,
        }
    }

    /// This spell copy with exceptions to its copiable values (rule
    /// 707.9b: "except the copy isn't legendary"). Only for an
    /// `Effect::CopySpell`.
    pub fn copy_except(self, except: crate::ability::CopyExceptions) -> Effect {
        match self {
            Effect::CopySpell {
                spells,
                count,
                copy_targets,
                copier,
                stage,
                ..
            } => Effect::CopySpell {
                spells,
                count,
                except,
                copy_targets,
                copier,
                stage,
            },
            other => other,
        }
    }
    /// "[Player] gets N poison counters" (rule 122.1f): a number, or an
    /// `Amount` computed as it resolves.
    pub fn poison_counters(player: PlayerRef, count: impl Into<Amount>) -> Effect {
        Effect::player_counters(player, CounterKind::poison(), count)
    }
    /// "[Player] gets N [kind] counters" (rules 122.1, 122.6).
    pub fn player_counters(
        player: PlayerRef,
        counter: CounterKind,
        count: impl Into<Amount>,
    ) -> Effect {
        Effect::PlayerCounters {
            player,
            counter,
            count: count.into(),
        }
    }
    /// "[Player] gets {E}{E}" (rule 107.14: energy counters, 122.1): a
    /// number, or an `Amount` computed as it resolves ("you get {E} for
    /// each ...", "that many {E}").
    pub fn energy(player: PlayerRef, count: impl Into<Amount>) -> Effect {
        Effect::player_counters(player, CounterKind::energy(), count)
    }
    /// "[Player] gets an experience counter" (rules 122.1, 122.6): a number,
    /// or an `Amount` computed as it resolves.
    pub fn experience(player: PlayerRef, count: impl Into<Amount>) -> Effect {
        Effect::player_counters(player, CounterKind::experience(), count)
    }
    /// "[Player] pays {E}{E}" as an effect, not a cost (rule 107.14:
    /// removing that many energy counters; a player can't pay more than
    /// they have, so check that they have enough first, 118.3: "pay {E}{E}.
    /// If you can't, ..." is `Effect::if_else` on
    /// `Amount::energy(..)`). Its number (`Amount::named`) is how many were paid.
    pub fn pay_energy(player: PlayerRef, count: impl Into<Amount>) -> Effect {
        Effect::RemovePlayerCounters {
            player,
            counter: CounterKind::energy(),
            count: count.into(),
        }
    }
    /// "For each player, choose friend or foe. Each friend [`friend`]. Each
    /// foe [`foe`]" (rules 608.2c-d): the friends perform their actions
    /// before the foes. Each effect is written for its players
    /// (`PlayerRef::EachFriend`, `PlayerRef::EachFoe`).
    pub fn friend_or_foe(friend: Effect, foe: Effect) -> Effect {
        Effect::seq(vec![Effect::ChooseFriendOrFoe { asked: 0 }, friend, foe])
    }
    pub fn when(condition: Condition, then: Effect) -> Effect {
        Effect::If {
            condition,
            then: Box::new(then),
            otherwise: None,
        }
    }
    /// "You may tap N untapped [filter] you control. If you do, [then]"
    /// (rules 118.12, 701.26a: a cost paid as it resolves): its controller
    /// chooses whether to pay, then which N to tap; 118.3: with fewer than N
    /// such permanents it can't be paid, so nothing is asked and `then`
    /// doesn't happen.
    pub fn if_you_tap(filter: ObjectFilter, count: u32, then: Effect) -> Effect {
        let untapped = filter.you_control().tapped(false);
        Effect::when(
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(untapped.clone()),
                    what: Aggregate::Count,
                },
                n: count.min(i32::MAX as u32) as i32,
            },
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: untapped,
                        count: Amount::Fixed(count.min(i32::MAX as u32) as i32),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }
                    .named("to tap"),
                    Effect::Tap(Objects::named("to tap")),
                    then,
                ])),
            },
        )
    }
    /// "You may put N [filter cards] into [their owners'] graveyards. If you
    /// do, [then]" (rule 118.12: a cost paid as it resolves; "put a card an
    /// opponent owns from exile into that player's graveyard"): its
    /// controller chooses whether to, then which N; 118.3: with fewer than
    /// N such cards it can't be paid, so nothing is asked and `then`
    /// doesn't happen.
    pub fn if_you_put_into_graveyard(filter: ObjectFilter, count: u32, then: Effect) -> Effect {
        let n = count.min(i32::MAX as u32) as i32;
        Effect::when(
            Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(filter.clone()),
                    what: Aggregate::Count,
                },
                n,
            },
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, filter, count).named("processed"),
                    Effect::PutIntoGraveyard(Objects::named("processed")),
                    then,
                ])),
            },
        )
    }
    pub fn if_else(condition: Condition, then: Effect, otherwise: Effect) -> Effect {
        Effect::If {
            condition,
            then: Box::new(then),
            otherwise: Some(Box::new(otherwise)),
        }
    }
    /// "Choose [A], [B], or [C]" (creature types, rules 608.2d / 607.2d).
    pub fn choose_creature_type_among(among: &[&str]) -> Effect {
        Effect::ChooseCreatureTypeAmong {
            among: among.iter().map(|t| t.to_string()).collect(),
            secretly: false,
        }
    }
    /// "Choose a creature type other than [A]" (rules 608.2d / 607.2d).
    pub fn choose_creature_type_other_than(types: &[&str]) -> Effect {
        Effect::ChooseCreatureTypeOtherThan(types.iter().map(|t| t.to_string()).collect())
    }
    /// "Secretly choose [A], [B], or [C]" (creature types, rules 608.2d /
    /// 607.2d): hidden from the other players until revealed (701.20a).
    pub fn choose_creature_type_secretly(among: &[&str]) -> Effect {
        Effect::ChooseCreatureTypeAmong {
            among: among.iter().map(|t| t.to_string()).collect(),
            secretly: true,
        }
    }
    /// The source deals `amount` damage to the target at `target`.
    /// "Counter all [filter] spells and all abilities [who] control[s]"
    /// (rule 701.6a); `None` counters none of that kind.
    pub fn counter_all(
        spells: Option<ObjectFilter>,
        abilities: Option<crate::ability::Who>,
    ) -> Effect {
        Effect::CounterAll {
            spells,
            abilities,
            unless_pays: None,
        }
    }

    /// "... counter it unless its controller pays [cost]" (rule 118.12) on
    /// a `CounterAll`. Any other effect is a card-writing mistake (it would
    /// silently never ask): write it as `Effect::PayOrElse`.
    pub fn unless_pays(mut self, cost: ResolutionCost) -> Effect {
        match &mut self {
            Effect::CounterAll { unless_pays, .. } => *unless_pays = Some(cost),
            other => panic!("Effect::unless_pays applies to CounterAll only, not {other:?}"),
        }
        self
    }

    pub fn damage(amount: i32, to: impl Into<DamageTo>) -> Effect {
        Effect::DealDamage {
            from: Objects::This,
            to: to.into(),
            amount: Amount::Fixed(amount),
        }
    }
    /// "You may reveal a [filter] card you own from outside the game and
    /// put it into your hand" (rule 400.11b).
    pub fn from_outside_game_to_hand(filter: ObjectFilter) -> Effect {
        Effect::FromOutsideGame {
            filter,
            to: CardDestination::Hand,
            or_choose: None,
            count: 1,
        }
    }
    /// "Up to N cards you own from outside the game" (rule 400.11b), on a
    /// `FromOutsideGame`.
    pub fn up_to_cards(mut self, n: u32) -> Effect {
        if let Effect::FromOutsideGame { count, .. } = &mut self {
            *count = n;
        }
        self
    }
    /// "... or choose a [filter] card" (rules 400.11b, 406.3: "a face-up
    /// artifact card you own in exile"), on a `FromOutsideGame`: the
    /// objects matching `filter` may be chosen instead.
    pub fn or_choose(mut self, filter: ObjectFilter) -> Effect {
        if let Effect::FromOutsideGame { or_choose, .. } = &mut self {
            *or_choose = Some(filter);
        }
        self
    }
    /// "You may put a [filter] card you own from outside the game on top
    /// of your library" (rule 400.11b).
    pub fn from_outside_game_to_library_top(filter: ObjectFilter) -> Effect {
        Effect::FromOutsideGame {
            filter,
            to: CardDestination::TopOfLibrary,
            or_choose: None,
            count: 1,
        }
    }
    pub fn draw(count: i32) -> Effect {
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::Fixed(count),
        }
    }
    pub fn gain_life(amount: i32) -> Effect {
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Fixed(amount),
        }
    }
    /// The target creature gets +P/+T until end of turn.
    pub fn pump(what: impl Into<Objects>, power: i32, toughness: i32) -> Effect {
        Effect::Pump {
            what: what.into(),
            power: Amount::Fixed(power),
            toughness: Amount::Fixed(toughness),
        }
    }
    /// "Put [these Aura cards] onto the battlefield attached to [player]"
    /// (rules 303.4f, 702.5d).
    pub fn put_onto_battlefield_attached_to_player(what: Objects, player: PlayerRef) -> Effect {
        Effect::PutOntoBattlefieldAttachedToPlayer { what, player }
    }
    /// "Attach [this Aura] to a player" (rule 303.4j).
    pub fn attach_to_a_player(what: Objects) -> Effect {
        Effect::AttachToPlayer(PlayerToEnchant {
            what,
            to: crate::ability::Who::Any,
            another: false,
            at_random: false,
        })
    }
    /// "Attach [this Aura] to one of your opponents" (rule 303.4j).
    pub fn attach_to_an_opponent(what: Objects) -> Effect {
        Effect::AttachToPlayer(PlayerToEnchant {
            what,
            to: crate::ability::Who::Opponent,
            another: false,
            at_random: false,
        })
    }
    /// "Attach [this Aura] to another one of your opponents chosen at
    /// random" (rule 303.4j).
    pub fn attach_to_another_random_opponent(what: Objects) -> Effect {
        Effect::AttachToPlayer(PlayerToEnchant {
            what,
            to: crate::ability::Who::Opponent,
            another: true,
            at_random: true,
        })
    }
    /// "Put [these cards] onto the battlefield" / "return [this card] to
    /// the battlefield" under the controller's control.
    pub fn put_onto_battlefield(what: Objects) -> Effect {
        Effect::PutOntoBattlefield {
            what,
            owner_controls: false,
            tapped: false,
            counters: vec![],
            under: None,
            attached_to: None,
        }
    }
    /// "... with N [kind] counters on it" (rule 122.6a) on a
    /// `PutOntoBattlefield`; any other effect is unchanged.
    pub fn with_entry_counters(mut self, counter: CounterKind, amount: Amount) -> Effect {
        if let Effect::PutOntoBattlefield { counters, .. } = &mut self {
            counters.push((counter, amount));
        }
        self
    }
    /// "Exchange [player]'s [zone A] and [zone B]" (rules 701.12d,
    /// 701.12f): `Hand`, `Library` or `Graveyard`.
    pub fn exchange_zones(player: PlayerRef, a: FilterZone, b: FilterZone) -> Effect {
        Effect::ExchangeZones { player, a, b }
    }
    /// "[Player] [does it]" (rule 608.2c): `effect`, performed by that
    /// player (`Effect::PerformedBy`).
    pub fn performed_by(player: PlayerRef, effect: Effect) -> Effect {
        Effect::PerformedBy {
            player,
            effect: Box::new(effect),
        }
    }
    /// "Restart the game, leaving in exile [cards matching
    /// `leaving_in_exile`]. Then [`then`]" (rule 728,
    /// `Effect::RestartGame`).
    pub fn restart_game(leaving_in_exile: ObjectFilter, then: Effect) -> Effect {
        Effect::RestartGame {
            leaving_in_exile,
            then: Box::new(then),
        }
    }
    /// Rule 607.2a: the exiled `cards` are exiled with the object `with`
    /// denotes (`Effect::ExiledWith`).
    pub fn exiled_with(cards: Objects, with: Objects) -> Effect {
        Effect::ExiledWith { cards, with }
    }
    /// "This deals N damage to target [creature] `target`. Excess damage is
    /// dealt to [player] instead" (rules 120.4a, 120.10).
    pub fn damage_with_excess_to(amount: i32, target: usize, excess_to: PlayerRef) -> Effect {
        Effect::DealDamageWithExcessTo {
            from: Objects::This,
            to: Objects::Target(target),
            amount: Amount::Fixed(amount),
            excess_to,
        }
    }
    /// The source gets +P/+T until end of turn.
    pub fn pump_self(power: i32, toughness: i32) -> Effect {
        Effect::Pump {
            what: Objects::This,
            power: Amount::Fixed(power),
            toughness: Amount::Fixed(toughness),
        }
    }
    /// "Add {mana}."
    pub fn add_mana(mana: ManaType) -> Effect {
        Effect::produce(ManaProduce::Fixed(vec![mana]))
    }
    /// Plain mana production (no restriction, rider or persistence).
    pub fn produce(mana: ManaProduce) -> Effect {
        Effect::ProduceMana {
            mana,
            restriction: None,
            rider: None,
            persistent: false,
        }
    }
    /// "When you do, choose [up to] N —" (rules 603.12, 700.2d): a modal
    /// reflexive trigger with these modes (each its targets and effect).
    pub fn reflexive_modal(
        modes: Vec<(Vec<crate::target::TargetSpec>, Effect)>,
        choose: Amount,
        up_to: bool,
    ) -> Effect {
        Effect::ReflexiveModalTrigger {
            modes: modes
                .into_iter()
                .map(|(targets, effect)| crate::ability::SpellMode::new(targets, effect))
                .collect(),
            choose,
            up_to,
        }
    }

    pub fn create_tokens(token: CardDefinition, count: u32) -> Effect {
        Effect::create_tokens_for(PlayerRef::Controller, token, Amount::Fixed(count as i32))
    }

    /// "Create an [A] token, a [B] token, and a [C] token": all of them at
    /// once (`Effect::CreateTogether`).
    pub fn create_together(parts: Vec<Effect>) -> Effect {
        Effect::CreateTogether(parts)
    }

    /// The instruction and, if it's one that `named` or `joining` gave a
    /// name, the `Effect::Name` or `Effect::JoinName` after it.
    pub(crate) fn named_part(&self) -> (&Effect, Option<&Effect>) {
        if let Effect::Sequence(parts) = self
            && let [Effect::StartNaming, part, name] = &parts[..]
            && matches!(name, Effect::Name(_) | Effect::JoinName(_))
        {
            (part, Some(name))
        } else {
            (self, None)
        }
    }

    /// "[Player] creates `count` [token]s" (rules 111.2, 701.7).
    pub fn create_tokens_for(player: PlayerRef, token: CardDefinition, count: Amount) -> Effect {
        Effect::CreateTokens {
            player,
            token: Box::new(token),
            count,
            tapped: false,
            counters: vec![],
            attached_to: None,
        }
    }

    /// "Create [tokens] attached to [object]" (rules 303.4f, 303.7): on a
    /// `CreateTokens` or `CreateTokenCopies`, the tokens enter attached to
    /// each object `on` denotes (`count` for each); on a
    /// `put_onto_battlefield`, the cards enter attached to what `on` denotes
    /// (303.4f, 301.5c); on a `put_onto_battlefield_transformed`,
    /// "return it ... transformed ... attached to [object]" (303.4f, 712.11a);
    /// any other effect is unchanged.
    pub fn attached_to(mut self, on: Objects) -> Effect {
        match &mut self {
            Effect::CreateTokens { attached_to, .. }
            | Effect::PutOntoBattlefieldTransformedUnder { attached_to, .. } => {
                *attached_to = Some(EntersAttachedTo::Object(on))
            }
            Effect::CreateTokenCopies { attached_to, .. }
            | Effect::PutOntoBattlefield { attached_to, .. } => *attached_to = Some(on),
            _ => {}
        }
        self
    }

    /// The tokens this creates enter tapped (rule 110.5b): `tapped`.
    pub fn tokens_tapped(self) -> Effect {
        self.tapped()
    }

    /// The tokens this `CreateTokens` creates enter with `count` `counter`
    /// counters on them as well (rule 122.6a); any other effect is
    /// unchanged.
    pub fn entering_with_counters(mut self, counter: CounterKind, count: Amount) -> Effect {
        if let Effect::CreateTokens { counters, .. } = &mut self {
            counters.push((counter, count));
        }
        self
    }
    /// "Create `count` X/X [token]s, where X is `size`" (rule 111.4).
    pub fn sized_tokens(token: CardDefinition, count: Amount, size: Amount) -> Effect {
        Effect::sized_tokens_for(PlayerRef::Controller, token, count, size)
    }
    /// "[Player] creates `count` X/X [token]s" (rules 111.2, 111.4).
    pub fn sized_tokens_for(
        player: PlayerRef,
        token: CardDefinition,
        count: Amount,
        size: Amount,
    ) -> Effect {
        Effect::CreateSizedTokens {
            player,
            token: Box::new(token),
            count,
            size,
            toughness: None,
            of_chosen_color_and_type: false,
            tapped: false,
        }
    }
    /// "Create `count` `size`/`size` creature tokens of the chosen color and
    /// type" (rules 607.2d, 111.4).
    pub fn sized_tokens_of_chosen_color_and_type(count: Amount, size: Amount) -> Effect {
        let token = CardDefinition::creature_token("Token", &[], &[], 0, 0);
        match Effect::sized_tokens(token, count, size) {
            Effect::CreateSizedTokens {
                player,
                token,
                count,
                size,
                toughness,
                tapped,
                ..
            } => Effect::CreateSizedTokens {
                player,
                token,
                count,
                size,
                toughness,
                of_chosen_color_and_type: true,
                tapped,
            },
            _ => unreachable!(),
        }
    }
    /// "Create `count` [token]s whose power is `power` and toughness is
    /// `toughness`", both computed as the effect resolves (rules 111.4,
    /// 107.1b: either may be negative).
    pub fn sized_tokens_pt(
        token: CardDefinition,
        count: Amount,
        power: Amount,
        toughness: Amount,
    ) -> Effect {
        match Effect::sized_tokens(token, count, power) {
            Effect::CreateSizedTokens {
                player,
                token,
                count,
                size,
                of_chosen_color_and_type,
                tapped,
                ..
            } => Effect::CreateSizedTokens {
                player,
                token,
                count,
                size,
                toughness: Some(toughness),
                of_chosen_color_and_type,
                tapped,
            },
            _ => unreachable!(),
        }
    }
    /// "... tapped" (rule 110.5b: it enters tapped, so it never "becomes
    /// tapped"): on an effect creating tokens (`create_tokens`,
    /// `sized_tokens`, a token copy) or putting a card onto the battlefield
    /// transformed (`put_onto_battlefield_transformed`) or face down
    /// (`cloak`, `manifest`).
    pub fn tapped(mut self) -> Effect {
        match &mut self {
            Effect::CreateTokens { tapped, .. }
            | Effect::CreateSizedTokens { tapped, .. }
            | Effect::CreateTokenCopies { tapped, .. }
            | Effect::PutOntoBattlefieldTransformedUnder { tapped, .. }
            | Effect::PutOntoBattlefieldFaceDown { tapped, .. } => *tapped = true,
            other => panic!(
                "`tapped` follows an effect that creates tokens or puts a card onto the battlefield transformed or face down, not {other:?}"
            ),
        }
        self
    }
    /// "Choose a counter on [the target at `target`]. Put an additional
    /// counter of that kind on it" (rules 122.6, 608.2d).
    pub fn another_counter_of_chosen_kind(target: usize) -> Effect {
        Effect::AnotherCounterOfChosenKind {
            on: Objects::Target(target),
            or_remove: false,
            optional: false,
        }
    }
    /// "For each of [these], choose a counter on it. You may put an
    /// additional counter of that kind on it" (rules 122.6, 608.2d).
    pub fn may_put_another_counter_of_chosen_kind(on: Objects) -> Effect {
        Effect::AnotherCounterOfChosenKind {
            on,
            or_remove: false,
            optional: true,
        }
    }
    /// "... Remove that counter from it or put another of those counters
    /// on it" on an `AnotherCounterOfChosenKind`.
    pub fn or_remove_it(mut self) -> Effect {
        match &mut self {
            Effect::AnotherCounterOfChosenKind { or_remove, .. } => *or_remove = true,
            other => panic!("`or_remove_it` follows AnotherCounterOfChosenKind, not {other:?}"),
        }
        self
    }
    pub fn plus_one_counters_on_self(count: u32) -> Effect {
        Effect::PutCounters {
            on: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(count as i32),
        }
    }
    /// These objects gain an ability until end of turn (613.1f).
    pub fn gain_ability(what: Objects, ability: crate::ability::Ability) -> Effect {
        Effect::Continuous {
            what,
            kind: crate::state::ContinuousEffectKind::GainAbility(Box::new(ability)),
            until_end_of_turn: true,
        }
    }
    /// "[These objects] gain protection from each of your opponents until end
    /// of turn" (rules 702.16i, 702.16k): one protection for each of them,
    /// from what that player controls. The opponents are the controller's as
    /// this resolves, whoever controls the objects later.
    pub fn gain_protection_from_each_opponent(what: Objects) -> Effect {
        Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(Effect::gain_ability(
                what,
                crate::ability::Ability::ProtectionFrom(
                    ObjectFilter::in_zone(crate::target::FilterZone::Any)
                        .controlled_by_that_player(),
                ),
            )),
        }
    }
    /// "Until end of turn, [these objects] lose '[ability]'" (rules 613.1f,
    /// 113.10b).
    pub fn lose_ability(what: Objects, ability: crate::ability::Ability) -> Effect {
        Effect::until_end_of_turn(
            what,
            crate::state::ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_abilities: vec![ability],
                ..Default::default()
            }),
        )
    }
    /// "Until end of turn, [these objects] lose protection from [color]"
    /// (rules 613.1f, 702.16h).
    pub fn lose_protection_from(what: Objects, color: crate::mana::Color) -> Effect {
        Effect::until_end_of_turn(
            what,
            crate::state::ContinuousEffectKind::Characteristics(CharacteristicChanges {
                lose_protection_from: vec![color],
                ..Default::default()
            }),
        )
    }
    /// These objects gain a keyword until end of turn.
    pub fn gain_keyword(what: Objects, keyword: Keyword) -> Effect {
        Effect::gain_ability(what, crate::ability::Ability::Keyword(keyword))
    }
    /// A continuous effect until end of turn.
    /// "Change the text of [these objects] by replacing all instances of
    /// one [color word / basic land type] with another" (rules 612.1,
    /// 612.2), indefinitely (611.2a); `None`: "one color word with another
    /// or one basic land type with another".
    pub fn change_text_words(what: Objects, words: Option<TextWordKind>) -> Effect {
        Effect::ChangeTextWords {
            what,
            words,
            until_end_of_turn: false,
        }
    }
    /// "Change the text of [these objects] by replacing all instances of
    /// one [color word / basic land type] with another until end of turn"
    /// (rules 612.1, 611.2a); `None`: "one color word with another or one
    /// basic land type with another".
    pub fn change_text_until_end_of_turn(what: Objects, words: Option<TextWordKind>) -> Effect {
        Effect::ChangeTextWords {
            what,
            words,
            until_end_of_turn: true,
        }
    }
    /// "Change the text of [these objects] by replacing all instances of
    /// one creature type with [type]" (rules 612.1, 612.2a), indefinitely
    /// (611.2a).
    pub fn change_creature_type_text_to(what: Objects, to: &str) -> Effect {
        Effect::ChangeCreatureTypeText {
            what,
            not_to: vec![],
            to: Some(to.into()),
        }
    }
    pub fn until_end_of_turn(what: Objects, kind: crate::state::ContinuousEffectKind) -> Effect {
        Effect::Continuous {
            what,
            kind,
            until_end_of_turn: true,
        }
    }
    /// "[They] don't untap during [whose] next untap step" (rules 502.3,
    /// 611.2a): a "doesn't untap" restriction through that untap step;
    /// `whose` as for `ForAsLongAs::ThroughNextUntapStep` (`None`: "its
    /// controller's"). "Attacking creatures don't untap" are the ones
    /// attacking now, each held until its own next untap step.
    pub fn doesnt_untap_during_next_untap_step(what: Objects, whose: Option<PlayerRef>) -> Effect {
        if let Objects::Matching(_) = what {
            return Effect::seq(vec![
                Effect::Call {
                    name: "held".into(),
                    what,
                },
                Effect::doesnt_untap_during_next_untap_step(Objects::named("held"), whose),
            ]);
        }
        Effect::ForAsLongAs {
            condition: ForAsLongAs::ThroughNextUntapStep(whose),
            effect: Box::new(Effect::restrict(
                what,
                crate::ability::Restriction::DoesntUntap,
            )),
        }
    }
    /// "[They] don't untap during [whose] next `steps` untap steps" (rules
    /// 502.3, 611.2a); `whose` as for `doesnt_untap_during_next_untap_step`.
    pub fn doesnt_untap_during_next_untap_steps(
        what: Objects,
        whose: Option<PlayerRef>,
        steps: u32,
    ) -> Effect {
        Effect::ForAsLongAs {
            condition: ForAsLongAs::ThroughNextUntapSteps { whose, steps },
            effect: Box::new(Effect::restrict(
                what,
                crate::ability::Restriction::DoesntUntap,
            )),
        }
    }
    /// "[Object] doesn't untap during its controller's untap step for as
    /// long as [object] is [filter]" (rules 502.3, 611.2b), e.g. "for as
    /// long as this artifact remains tapped".
    pub fn doesnt_untap_for_as_long_as(
        what: Objects,
        while_object: Objects,
        is: crate::target::ObjectFilter,
    ) -> Effect {
        Effect::ForAsLongAs {
            condition: ForAsLongAs::Matches {
                what: while_object,
                filter: is,
            },
            effect: Box::new(Effect::restrict(
                what,
                crate::ability::Restriction::DoesntUntap,
            )),
        }
    }
    /// "The next time a [filter] source of your choice would deal damage to
    /// you this turn, prevent that damage" (rules 609.7, 615.8, 615.9),
    /// then `then` (615.5). The source is a permanent or a spell, chosen
    /// as the effect is created (609.7a); it must still have the stated
    /// quality when it would deal the damage, or nothing is prevented
    /// (609.7b, the shield's `recheck`).
    pub fn prevent_next_from_chosen_source(filter: ObjectFilter, then: Option<Effect>) -> Effect {
        let mut shield = DamageShield::to(DamageTo::Players(PlayerRef::Controller)).next_time();
        shield.then = then.map(Box::new);
        shield.from_chosen_source(filter)
    }
    /// "Prevent the next N damage that would be dealt to [the target at
    /// `target`] this turn" (rule 615.7), a permanent or a player.
    pub fn prevent_next_damage_to_target(target: impl Into<DamageTo>, amount: Amount) -> Effect {
        DamageShield::to(target.into()).next(amount).effect()
    }
    /// "Prevent all damage that would be dealt to [players] this turn".
    pub fn prevent_damage_to_players(players: PlayerRef) -> Effect {
        DamageShield::to(DamageTo::Players(players)).effect()
    }
    /// "[Chooser] chooses `count` [filter]" (rule 608.2d): exactly that
    /// many (all of them if fewer), the chosen objects becoming
    /// its result (`Objects::named`). `count` may be `u32::MAX` with `up_to` for
    /// "any number of".
    /// "You get an additional [step] after this step" (rules 500.9,
    /// 500.10a).
    pub fn additional_step(step: crate::turn::Step) -> Effect {
        Effect::additional_step_for(PlayerRef::Controller, step)
    }
    /// "[That player] gets an additional [step] after this step" (rules
    /// 500.9, 500.10a: only on their own turn).
    pub fn additional_step_for(player: PlayerRef, step: crate::turn::Step) -> Effect {
        Effect::AdditionalStep(AdditionalStep { step, player })
    }
    /// "[Player] skips their next combat phase" (rules 500.11, 614.10a).
    pub fn skip_next_combat_phase(player: PlayerRef) -> Effect {
        Effect::SkipNextCombatPhase(SkipCombatPhase {
            player,
            this_turn: false,
        })
    }
    /// "[Player] skips their next combat phase this turn" (rules 500.11,
    /// 611.2a): nothing if they have no more of them this turn.
    pub fn skip_next_combat_phase_this_turn(player: PlayerRef) -> Effect {
        Effect::SkipNextCombatPhase(SkipCombatPhase {
            player,
            this_turn: true,
        })
    }
    pub fn choose_objects(chooser: PlayerRef, filter: ObjectFilter, count: u32) -> Effect {
        Effect::ChooseObjects {
            chooser,
            filter,
            count: Amount::Fixed(count.min(i32::MAX as u32) as i32),
            add_to_chosen: false,
            per_type: false,
            up_to: false,
            together: vec![],
        }
    }
    /// "[Chooser] chooses any number of [filter]" (rule 608.2d), none
    /// included; the chosen objects become its result (`Objects::named`).
    pub fn choose_any_number(chooser: PlayerRef, filter: ObjectFilter) -> Effect {
        Effect::ChooseObjects {
            chooser,
            filter,
            count: Amount::Fixed(i32::MAX),
            add_to_chosen: false,
            per_type: false,
            up_to: true,
            together: vec![],
        }
    }
    /// "Separate [the cards] into two piles. [Chooser] chooses one of those
    /// piles. Put that pile [chosen] and the other [other]" (rules 700.3,
    /// 608.2d): the controller separates (or the player a surrounding
    /// `ChosenBy` names). `.face_down_pile()` adjusts it.
    pub fn separate_piles(
        from: CardSource,
        chooser: PlayerRef,
        chosen: CardDestination,
        other: CardDestination,
    ) -> Effect {
        Effect::SeparatePiles {
            from,
            chooser,
            chosen,
            other,
            face_down_pile: false,
            all_face_down: false,
            piles: 2,
            at_random: false,
            add_to_chosen: false,
            choose_later: false,
        }
    }
    /// On `separate_piles`: only separate; a later `Effect::ChoosePile` has
    /// one of the piles chosen (`Effect::SeparatePiles::choose_later`).
    pub fn pile_chosen_later(mut self) -> Effect {
        if let Effect::SeparatePiles { choose_later, .. } = &mut self {
            *choose_later = true;
        }
        self
    }
    /// "[Chooser] chooses [a land of each basic land type / one card of each
    /// color] from among [`from`]" (rule 608.2d): one object for each of
    /// `kinds` in turn, where there is one; an object of several kinds may
    /// be chosen for each of them. They all join its result (`Objects::named`) (so
    /// each player in turn can choose before anything happens, 101.4).
    pub fn choose_one_of_each(
        chooser: PlayerRef,
        from: ObjectFilter,
        kinds: Vec<ObjectFilter>,
    ) -> Effect {
        Effect::Sequence(
            kinds
                .into_iter()
                .map(|kind| Effect::ChooseObjects {
                    chooser,
                    filter: from
                        .clone()
                        .with(crate::target::Predicate::AnyOf(vec![kind.clone()])),
                    count: Amount::Fixed(1),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    // The words of the choice say which kind it is.
                    together: vec![crate::target::Together::EachMatchesADifferent(vec![kind])],
                })
                .collect(),
        )
    }
    /// On `separate_piles`: into `n` piles instead of two (rule 700.3).
    pub fn into_piles(mut self, n: u32) -> Effect {
        if let Effect::SeparatePiles { piles, .. } = &mut self {
            *piles = n.max(1);
        }
        self
    }
    /// On `separate_piles`: "chooses one of [the] piles at random" (each
    /// pile equally likely, empty ones included, rule 700.3d).
    pub fn pile_chosen_at_random(mut self) -> Effect {
        if let Effect::SeparatePiles { at_random, .. } = &mut self {
            *at_random = true;
        }
        self
    }
    /// On `separate_piles`: the chosen pile joins its result (`Objects::named`)
    /// ("each player separates ..., then each player sacrifices [their
    /// chosen pile]": rules 608.2e, 101.4).
    pub fn pile_added_to_chosen(mut self) -> Effect {
        if let Effect::SeparatePiles { add_to_chosen, .. } = &mut self {
            *add_to_chosen = true;
        }
        self
    }
    /// On `separate_piles`: "looks at [the cards] and separates them into two
    /// face-down piles" (rule 406.3).
    pub fn face_down_piles(mut self) -> Effect {
        if let Effect::SeparatePiles { all_face_down, .. } = &mut self {
            *all_face_down = true;
        }
        self
    }
    /// On `separate_piles`: "separate them into a face-down pile and a
    /// face-up pile" (rule 406.3).
    pub fn face_down_pile(mut self) -> Effect {
        if let Effect::SeparatePiles { face_down_pile, .. } = &mut self {
            *face_down_pile = true;
        }
        self
    }
    /// "Reveal the top [N] cards of your library" (rule 701.20a), which
    /// stay there (701.20b) for the instructions that follow.
    pub fn reveal_top(count: Amount) -> Effect {
        Effect::Reveal(Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(count),
        })
    }
    /// "Look at [player]'s hand" (rule 701.20e): the controller looks at
    /// the cards in the hand of the player `whose` denotes ("target
    /// player's": `ControllerFilter::TargetPlayer(0)`).
    pub fn look_at_hand(whose: crate::target::ControllerFilter) -> Effect {
        Effect::LookAt {
            what: Objects::Matching(ObjectFilter::card_in_hand().controlled_by(whose)),
            player: PlayerRef::Controller,
        }
    }
    /// "Flip [N] coins" (rule 705.2: only heads or tails matters); how many
    /// came up heads is its number.
    pub fn flip_coins(count: impl Into<Amount>) -> Effect {
        Effect::FlipCoins {
            count: count.into(),
            called: false,
        }
    }
    /// "Flip [N] coins. For each flip you win, ..." (rule 705.2: each is
    /// called); how many were won is its number.
    pub fn flip_and_call_coins(count: impl Into<Amount>) -> Effect {
        Effect::FlipCoins {
            count: count.into(),
            called: true,
        }
    }
    /// "Flip a coin until you lose a flip" (rule 705.2); how many were won
    /// is its number.
    pub fn flip_coins_until_lost(player: PlayerRef) -> Effect {
        Effect::FlipCoinsUntilLost {
            player,
            at_most: None,
        }
    }
    /// "Flip a coin for each [object]" (rule 705.2); the tails ones are
    /// its result (`Objects::named`).
    pub fn flip_coin_for_each(what: Objects) -> Effect {
        Effect::FlipCoinForEach(what)
    }
    /// "Flip a coin. If you win the flip, [won]. If you lose, [lost]"
    /// (rule 705.2).
    pub fn flip_coin(won: Option<Effect>, lost: Option<Effect>) -> Effect {
        Effect::FlipCoin {
            player: PlayerRef::Controller,
            won: won.map(Box::new),
            lost: lost.map(Box::new),
        }
    }
    /// "Reselect its target at random" (rule 115.7), for one with a single
    /// target.
    pub fn reselect_target_at_random(target: Objects) -> Effect {
        Effect::ReselectTargetAtRandom {
            target,
            every: false,
            not_objects: None,
            not_players: None,
        }
    }
    /// "Reselect the targets at random. The new targets can't be
    /// [`players`] or [`objects`]" (rule 115.7).
    pub fn reselect_targets_at_random_but(
        target: Objects,
        players: crate::target::ControllerFilter,
        objects: ObjectFilter,
    ) -> Effect {
        Effect::ReselectTargetAtRandom {
            target,
            every: true,
            not_objects: Some(objects),
            not_players: Some(players),
        }
    }
    /// "You may copy [the card]. If you do, you may cast the copy [without
    /// paying its mana cost]" (rules 707.12, 112.1b): `CastCopyOf`;
    /// `.costing_less(n)` reduces the copy's cost.
    pub fn cast_copy_of(what: Objects, free: bool) -> Effect {
        Effect::CastCopyOf {
            what,
            free,
            less: 0,
            cost: None,
        }
    }
    /// "That spell / that copy costs {N} less to cast" (rules 601.2f,
    /// 118.7a), on a `CastCopyOf` or `CastIfAble`; anything else is
    /// unchanged.
    pub fn costing_less(mut self, n: u32) -> Effect {
        if let Effect::CastCopyOf { less, .. } | Effect::CastIfAble { less, .. } = &mut self {
            *less = n;
        }
        self
    }
    /// "You may cast the copy by [costs] rather than paying its mana cost"
    /// (rule 118.9), on a `CastCopyOf`; anything else is unchanged.
    pub fn copy_cast_by(mut self, costs: Vec<crate::ability::Cost>) -> Effect {
        if let Effect::CastCopyOf { cost, .. } = &mut self {
            *cost = Some(OfferedCost::rather_than_mana_cost(costs));
        }
        self
    }
    /// "You may cast any number of spells from among [these cards]
    /// [without paying their mana costs]" (rule 608.2g): `CastAnyNumber`
    /// with no limit and no lands; `.cast_up_to(n)` / `.playing_lands()` change
    /// that.
    pub fn cast_any_number(what: Objects, free: bool) -> Effect {
        Effect::CastAnyNumber {
            what,
            free,
            max: None,
            play_lands: false,
            spells: None,
            max_total_mana_value: None,
            exiled_instead_of_graveyard: false,
        }
    }
    /// "If a spell cast this way would be put into your graveyard, exile it
    /// instead" (rules 614.1a, 400.7h), on a `CastIfAble` or
    /// `CastAnyNumber`; anything else is unchanged.
    pub fn exiled_instead_of_graveyard(mut self) -> Effect {
        if let Effect::CastIfAble {
            exiled_instead_of_graveyard,
            ..
        }
        | Effect::CastAnyNumber {
            exiled_instead_of_graveyard,
            ..
        } = &mut self
        {
            *exiled_instead_of_graveyard = true;
        }
        self
    }
    /// "You may cast up to N spells from among them" (rule 608.2g), on a
    /// `CastAnyNumber`; anything else is unchanged.
    pub fn cast_up_to(mut self, n: u32) -> Effect {
        if let Effect::CastAnyNumber { max, .. } = &mut self {
            *max = Some(n);
        }
        self
    }
    /// "[Instant and/or sorcery] spells" (rules 601.2b-c, 601.3: judged on
    /// the spell as proposed, 709.3, 712.9, 716.3), on a `CastIfAble` or
    /// `CastAnyNumber`: only spells matching `spells` may be cast by it;
    /// anything else is unchanged.
    pub fn casting_spells(mut self, filter: ObjectFilter) -> Effect {
        if let Effect::CastIfAble { spells, .. } | Effect::CastAnyNumber { spells, .. } = &mut self
        {
            *spells = Some(filter);
        }
        self
    }
    /// "With total mana value N or less" (rules 601.2b-c, 202.3: the spells
    /// as cast), on a `CastAnyNumber`; anything else is unchanged.
    pub fn total_mana_value_at_most(mut self, n: Amount) -> Effect {
        if let Effect::CastAnyNumber {
            max_total_mana_value,
            ..
        } = &mut self
        {
            *max_total_mana_value = Some(n);
        }
        self
    }
    /// "[You] may cast [it] [without paying its mana cost]" (rule 608.2g:
    /// cast while this resolves): `CastIfAble` for the controller,
    /// optional, with no other terms; `.casting_spells(..)` and
    /// `.cast_mana_value_at_most(..)` add them.
    pub fn may_cast(what: Objects, free: bool) -> Effect {
        Effect::CastIfAble {
            less: 0,
            what,
            player: PlayerRef::Controller,
            free,
            optional: true,
            exiled_instead_of_graveyard: false,
            cost: None,
            any_mana: false,
            transformed: false,
            face_down: false,
            spell_max_mana_value: None,
            spells: None,
        }
    }
    /// [`Effect::OneByOne`]: `doing` with each of `what`.
    pub fn one_by_one(what: Objects, doing: Effect) -> Effect {
        Effect::OneByOne {
            what,
            doing: Box::new(doing),
            chosen: false,
        }
    }

    /// "You may play the exiled card without paying its mana cost" (each of
    /// them, rule 607.3): a land is played as the land play, if able, and
    /// anything else cast (406.3a, 305.9).
    pub fn may_play_the_exiled_card() -> Effect {
        let card = || Objects::Called(Name::IN_TURN);
        Effect::one_by_one(
            Objects::ExiledWithThis,
            Effect::if_else(
                Condition::Matches {
                    what: card(),
                    filter: ObjectFilter::in_zone(FilterZone::Exile)
                        .with(Predicate::TypeFaceUp(vec![CardType::Land])),
                },
                Effect::Optional {
                    effect: Box::new(Effect::PlayLand(card())),
                },
                Effect::may_cast(card(), true),
            ),
        )
    }

    /// "You may copy the exiled card. If you do, you may cast the copy
    /// without paying its mana cost" (each of them, rule 607.3; 707.12):
    /// declining the cast is declining the copy.
    pub fn may_cast_a_copy_of_the_exiled_card() -> Effect {
        Effect::one_by_one(
            Objects::ExiledWithThis,
            Effect::Optional {
                effect: Box::new(Effect::cast_copy_of(Objects::Called(Name::IN_TURN), true)),
            },
        )
    }

    /// "Pay its suspend cost rather than its mana cost" (rules 118.9,
    /// 702.62a), on a `CastIfAble`: cards without one aren't offered.
    /// Anything else is unchanged.
    pub fn for_its_suspend_cost(mut self) -> Effect {
        if let Effect::CastIfAble { cost, .. } = &mut self {
            *cost = Some(OfferedCost::its_suspend_cost());
        }
        self
    }

    /// "You may play [it] [without paying its mana cost]" (rules 701.18b,
    /// 608.2g, 305.3): cast it, or play it as a land if you have a land
    /// play left.
    pub fn may_play_now(what: Objects, free: bool) -> Effect {
        Effect::PlayIfAble {
            what,
            player: PlayerRef::Controller,
            free,
            optional: true,
            mana_from: None,
        }
    }
    /// "[That player] may cast [it]" (rule 608.2c: the player the
    /// instruction names casts it), on a `CastIfAble`; anything else is
    /// unchanged.
    pub fn cast_by(mut self, who: PlayerRef) -> Effect {
        if let Effect::CastIfAble { player, .. } = &mut self {
            *player = who;
        }
        self
    }
    /// "By paying [mana] in addition to its other costs" (rule 118.8), on a
    /// `CastIfAble`; anything else is unchanged.
    pub fn cast_paying_also(mut self, mana: &str) -> Effect {
        if let Effect::CastIfAble { cost, .. } = &mut self {
            *cost = Some(OfferedCost::in_addition(mana));
        }
        self
    }
    /// "Cast that card face down as a 2/2 creature spell. If the creature
    /// that spell becomes would assign or deal damage, be dealt damage or
    /// become tapped, instead it's turned face up and [does so]" (rule
    /// 708.4), on a `CastIfAble`; anything else is unchanged.
    pub fn cast_face_down(mut self) -> Effect {
        if let Effect::CastIfAble { face_down, .. } = &mut self {
            *face_down = true;
        }
        self
    }
    /// "If that spell's mana value is N or less" (rule 601.2b-c), on a
    /// `CastIfAble`; anything else is unchanged.
    pub fn cast_mana_value_at_most(mut self, n: Amount) -> Effect {
        if let Effect::CastIfAble {
            spell_max_mana_value,
            ..
        } = &mut self
        {
            *spell_max_mana_value = Some(n);
        }
        self
    }
    /// "You may play lands and cast spells from among them" (rule 305.1),
    /// on a `CastAnyNumber`; anything else is unchanged.
    pub fn playing_lands(mut self) -> Effect {
        if let Effect::CastAnyNumber { play_lands, .. } = &mut self {
            *play_lands = true;
        }
        self
    }
    /// "Copy [these cards]. You may cast up to `max` of the copies without
    /// paying their mana costs" (rules 707.12, 118.9).
    pub fn cast_copies_free(what: Objects, max: u32) -> Effect {
        Effect::CastCopiesUpTo {
            what,
            max,
            paying_costs: false,
        }
    }
    /// "Copy [these cards]. You may cast any number of the copies" (rule
    /// 707.12: cast paying their costs, 601.2f-h).
    pub fn cast_copies_paying(what: Objects) -> Effect {
        Effect::CastCopiesUpTo {
            what,
            max: u32::MAX,
            paying_costs: true,
        }
    }
    /// A delayed triggered ability (rule 603.7) with no targets of its own.
    /// "[From] deals N damage to [one] and M damage to [another]": the
    /// damage of every part dealt at the same time (rules 120.3, 608.2h;
    /// `Effect::DealDamageAtOnce`).
    pub fn damage_at_once(from: Objects, parts: Vec<(DamageTo, Amount)>) -> Effect {
        Effect::DealDamageAtOnce {
            from,
            parts,
            also: vec![],
        }
    }
    /// "... and [from] deals [amount] damage to [to]": another source's
    /// damage in the same instruction as this `DealDamage` /
    /// `DealDamageAtOnce`, all dealt at the same time (rules 120.3, 120.4a,
    /// 608.2h): "it deals damage equal to its power to target creature and
    /// that creature deals damage equal to its power to this creature",
    /// which isn't a fight (701.14). Any other effect is unchanged.
    pub fn and_deals(self, from: Objects, to: DamageTo, amount: Amount) -> Effect {
        match self {
            Effect::DealDamage {
                from: first,
                to: first_to,
                amount: first_amount,
            } => Effect::DealDamageAtOnce {
                from: first,
                parts: vec![(first_to, first_amount)],
                also: vec![(from, to, amount)],
            },
            Effect::DealDamageAtOnce {
                from: first,
                parts,
                mut also,
            } => {
                also.push((from, to, amount));
                Effect::DealDamageAtOnce {
                    from: first,
                    parts,
                    also,
                }
            }
            other => other,
        }
    }

    /// "[This delayed triggered ability] unless [payer] pays [cost] before
    /// that [step]" (rules 116.2c, 603.7): the delayed trigger, then the
    /// special action that stops it (`MayPayToStopDelayedTrigger`).
    pub fn unless_paid_before(self, payer: PlayerRef, cost: crate::mana::ManaCost) -> Effect {
        Effect::Sequence(vec![
            self,
            Effect::MayPayToStopDelayedTrigger { payer, cost },
        ])
    }
    pub fn delayed(at: crate::state::DelayedAt, effect: Effect) -> Effect {
        Effect::Delayed {
            at,
            effect: Box::new(effect),
            targets: vec![],
            this_turn: false,
        }
    }
    /// A delayed triggered ability with its own targets (rule 603.3d:
    /// chosen as it's put on the stack), which come first in its effect's
    /// target indices, before the objects it was created about.
    pub fn delayed_targeting(
        at: crate::state::DelayedAt,
        targets: Vec<crate::target::TargetSpec>,
        effect: Effect,
    ) -> Effect {
        Effect::Delayed {
            at,
            effect: Box::new(effect),
            targets,
            this_turn: false,
        }
    }
    /// "[When ...] this turn" (rule 603.7b): this delayed triggered ability
    /// ends with the turn if it hasn't triggered.
    pub fn this_turn(self) -> Effect {
        match self {
            Effect::Delayed {
                at,
                effect,
                targets,
                ..
            } => Effect::Delayed {
                at,
                effect,
                targets,
                this_turn: true,
            },
            other => panic!("only delayed triggered abilities last this turn: {other:?}"),
        }
    }
    /// "Until end of turn, you may [...]" (rule 113.1b): the controller
    /// gets these abilities (`Effect::GrantPlayerAbilities`).
    pub fn grant_player_abilities(abilities: Vec<crate::ability::Ability>) -> Effect {
        Effect::GrantPlayerAbilities {
            player: PlayerRef::Controller,
            abilities,
            about: None,
        }
    }
    /// "[That player] ... this turn" (rule 113.1b): each player `player`
    /// denotes gets these abilities until end of turn, "you" in them being
    /// that player.
    pub fn grant_player_abilities_to(
        player: PlayerRef,
        abilities: Vec<crate::ability::Ability>,
    ) -> Effect {
        Effect::GrantPlayerAbilities {
            player,
            abilities,
            about: None,
        }
    }
    /// "[Player] [has / gets] [ability] until end of turn" (rules 113.1b,
    /// 613.10): a static ability given to each player this denotes; wrapped
    /// in `ForAsLongAs` it lasts that long ("that player can't get counters
    /// for as long as this creature remains on the battlefield").
    pub fn player_gets(player: PlayerRef, ability: crate::ability::StaticAbility) -> Effect {
        Effect::GrantPlayerAbilities {
            player,
            abilities: vec![crate::ability::Ability::Static(ability)],
            about: None,
        }
    }
    /// "You control target player during [that player's next turn]" (rule
    /// 724.1): the player target at `target` is controlled for as long as
    /// `during` says.
    pub fn control_player(target: usize, during: ForAsLongAs) -> Effect {
        Effect::ForAsLongAs {
            condition: during,
            effect: Box::new(Effect::player_gets(
                PlayerRef::Controller,
                crate::ability::StaticAbility::controls_player(
                    crate::target::ControllerFilter::TargetPlayer(target),
                ),
            )),
        }
    }
    /// What an effect says of particular objects without changing their
    /// characteristics ("target creature can't block this turn", "if it
    /// would die this turn, exile it instead"): `rule`'s filter is those
    /// objects. It's no ability of theirs, so losing all abilities doesn't
    /// end it (rule 113.12); the controller has it, for the turn or as long
    /// as the effect it's wrapped in says. Rule 611.2c: a set described
    /// (`Objects::Matching`) isn't fixed, since it changes no
    /// characteristics: "creatures you control can't be blocked this turn"
    /// covers those that arrive later. "Those creatures" is a set some
    /// instruction names (`.named(..)`).
    pub fn rule_about(
        what: Objects,
        rule: impl FnOnce(ObjectFilter) -> crate::ability::StaticAbility,
    ) -> Effect {
        match what {
            Objects::Matching(filter) => Effect::this_turn_only(rule(filter)),
            what => Effect::GrantPlayerAbilities {
                player: PlayerRef::Controller,
                abilities: vec![crate::ability::Ability::Static(rule(ObjectFilter::them()))],
                about: Some(what),
            },
        }
    }
    /// "[These creatures] block [that attacker] this turn if able" (rule
    /// 509.1c).
    pub fn must_block(what: Objects, attacker: Objects) -> Effect {
        Effect::restrict(
            what,
            crate::ability::Restriction::BlocksEachIfAble(
                ObjectFilter::in_zone(FilterZone::Any).among(attacker),
            ),
        )
    }
    /// "[These objects] [can't block / must be blocked if able / ...] this
    /// turn" (`Effect::rule_about`).
    pub fn restrict(what: Objects, restriction: crate::ability::Restriction) -> Effect {
        Effect::rule_about(what, |filter| crate::ability::StaticAbility::Restriction {
            filter,
            restriction,
        })
    }
    /// "If [it] would die this turn, exile it instead" (rule 614.1a).
    pub fn exile_instead_of_dying(what: Objects) -> Effect {
        Effect::rule_about(what, |mut it| {
            // Rule 700.4: put into a graveyard from the battlefield.
            it.zone = FilterZone::Battlefield;
            crate::ability::StaticAbility::Replace {
                event: crate::ability::ProposedEvent::PutIntoGraveyard { what: it },
                instead: crate::ability::Instead::Exile,
            }
        })
    }
    /// "If [that spell] would be put into a graveyard, exile it instead"
    /// (rule 614.1a), from wherever it would go there (countered, resolved).
    pub fn exile_instead_of_graveyard(what: Objects) -> Effect {
        Effect::for_the_rest_of_the_game(Effect::rule_about(what, |it| {
            crate::ability::StaticAbility::Replace {
                event: crate::ability::ProposedEvent::PutIntoGraveyard { what: it },
                instead: crate::ability::Instead::Exile,
            }
        }))
    }
    /// "If [it] would leave the battlefield, exile it instead of putting it
    /// anywhere else" (rule 614.1a), for as long as it stays there (400.7).
    pub fn exile_instead_of_leaving(what: Objects) -> Effect {
        Effect::for_the_rest_of_the_game(Effect::rule_about(what, |it| {
            crate::ability::StaticAbility::Replace {
                event: crate::ability::ProposedEvent::LeavesBattlefield { what: it },
                instead: crate::ability::Instead::Exile,
            }
        }))
    }
    /// "The damage [this source] deals can't be prevented this turn" (rule
    /// 615.12).
    pub fn damage_by_cant_be_prevented(what: Objects) -> Effect {
        Effect::rule_about(
            what,
            crate::ability::StaticAbility::damage_from_cant_be_prevented,
        )
    }
    /// "You have no maximum hand size for the rest of the game" (rule
    /// 402.2).
    pub fn no_maximum_hand_size_for_the_rest_of_the_game() -> Effect {
        Effect::for_the_rest_of_the_game(Effect::player_gets(
            PlayerRef::Controller,
            crate::ability::StaticAbility::NoMaximumHandSize,
        ))
    }
    /// "After this phase, there is an additional combat phase" (rule 500.8).
    pub fn additional_combat_phase() -> Effect {
        Effect::AdditionalCombatPhase { only: None }
    }
    /// "After this main phase, there is an additional combat phase followed
    /// by an additional main phase" (rule 500.8).
    pub fn additional_combat_and_main_phase() -> Effect {
        Effect::AdditionalCombatAndMainPhase {
            after_main_phase: None,
        }
    }
    /// `effect` with no end (rule 611.2a), until what it's about is gone.
    pub fn for_the_rest_of_the_game(effect: Effect) -> Effect {
        Effect::ForAsLongAs {
            condition: ForAsLongAs::TheRestOfTheGame,
            effect: Box::new(effect),
        }
    }
    /// "[This] this turn", for something about the game or the controller
    /// ("damage can't be prevented this turn", rule 613.11): the controller
    /// has that static ability until end of turn.
    pub fn this_turn_only(ability: crate::ability::StaticAbility) -> Effect {
        Effect::player_gets(PlayerRef::Controller, ability)
    }
    /// "Scry N" (rule 701.22a); "scry X, where X is ..." with an `Amount`
    /// computed as it resolves (608.2h).
    pub fn scry(n: impl Into<Amount>) -> Effect {
        Effect::Scry(n.into())
    }
    /// "Fateseal N" (rule 701.29a): the top N of an opponent's library.
    pub fn fateseal(n: impl Into<Amount>) -> Effect {
        Effect::Fateseal {
            amount: n.into(),
            library: PlayerRef::EachOpponent,
        }
    }
    /// "Remove any number of [kind] counters from among [these objects]"
    /// (rules 122.1, 608.2d), of any kinds with `None`; its number
    /// (`Amount::named`) is how many.
    pub fn remove_counters_from_among(
        from: Objects,
        counter: impl Into<Option<CounterKind>>,
    ) -> Effect {
        Effect::RemoveCountersFromAmong {
            from,
            counter: counter.into(),
            count: None,
            max: None,
        }
    }
    /// "Remove N [kind] counters from among [these objects]" (rules 122.1,
    /// 608.2d), of any kinds with `None`: that many in all; its number
    /// (`Amount::named`) is how many were removed, fewer than N only if there
    /// were fewer.
    pub fn remove_n_counters_from_among(
        n: impl Into<Amount>,
        counter: impl Into<Option<CounterKind>>,
        from: Objects,
    ) -> Effect {
        Effect::RemoveCountersFromAmong {
            from,
            counter: counter.into(),
            count: Some(n.into()),
            max: None,
        }
    }
    /// "Remove up to N [kind] counters from among [these objects]" (rules
    /// 122.1, 608.2d); its number (`Amount::named`) is how many.
    pub fn remove_up_to_counters_from_among(
        from: Objects,
        counter: CounterKind,
        max: impl Into<Amount>,
    ) -> Effect {
        Effect::RemoveCountersFromAmong {
            from,
            counter: Some(counter),
            count: None,
            max: Some(max.into()),
        }
    }
    /// "Surveil N" (rule 701.25a).
    pub fn surveil(n: i32) -> Effect {
        Effect::Surveil(Amount::Fixed(n))
    }
    /// "Search [A] and/or [B] ..." (rules 608.2d, 701.23a): the player
    /// chooses which of these to search, one or several (a `ChoiceOf` among
    /// every nonempty combination, each `make` of the parts searched
    /// together, `CardSource::Several`).
    pub fn search_and_or(parts: Vec<CardSource>, make: impl Fn(CardSource) -> Effect) -> Effect {
        let n = parts.len();
        let mut options = vec![];
        for mask in 1u32..(1 << n) {
            let chosen: Vec<CardSource> = (0..n)
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| parts[i].clone())
                .collect();
            // Always `Several`, so only a library searched is shuffled.
            options.push(make(CardSource::Several(chosen)));
        }
        // Fewest zones first: each single zone, then the combinations.
        options.sort_by_key(|e| match e {
            Effect::ChooseCards {
                from: CardSource::Several(p),
                ..
            } => p.len(),
            _ => 0,
        });
        Effect::ChoiceOf(options)
    }
    /// "Search your library and/or outside the game for exactly `count`
    /// [filter] cards you own [with different names], then reveal those
    /// cards. [Chooser] chooses `to_hand` of them. Put the chosen cards into
    /// your hand and shuffle the rest into your library" (rules 701.23a,
    /// 400.11b).
    pub fn search_library_and_outside_game(
        filter: ObjectFilter,
        count: u32,
        different_names: bool,
        chooser: PlayerRef,
        to_hand: u32,
    ) -> Effect {
        Effect::SearchLibraryAndOutsideGame {
            filter,
            count,
            different_names,
            chooser,
            to_hand,
            library: true,
            graveyard: false,
        }
    }
    /// "Search your library, graveyard, and/or outside the game for a
    /// [filter] card you own, reveal it, and put it into your hand. If you
    /// search your library this way, shuffle" (rules 701.23a, 400.11b,
    /// 608.2d): the player chooses whether to search the library (the
    /// graveyard and outside the game are searched either way: searching
    /// them or not changes nothing but which cards may be found).
    pub fn search_library_graveyard_and_or_outside_game(filter: ObjectFilter) -> Effect {
        let search = |library| Effect::SearchLibraryAndOutsideGame {
            filter: filter.clone(),
            count: 1,
            different_names: false,
            chooser: PlayerRef::Controller,
            to_hand: 1,
            library,
            graveyard: true,
        };
        Effect::ChoiceOf(vec![search(true), search(false)])
    }
    /// "Search your library for [up to `max`] [filter] card(s), put [them]
    /// [destination], then shuffle" (rules 701.23a, 701.24a); `u32::MAX`
    /// is "any number of".
    pub fn search_library(filter: ObjectFilter, max: u32, destination: CardDestination) -> Effect {
        Effect::Search {
            shuffle: true,
            filter,
            max: Amount::Fixed(i32::try_from(max).unwrap_or(i32::MAX)),
            together: vec![],
            destination,
        }
    }
    /// "Search your library for [a card matching A] and [a card matching
    /// B] ..., put them [destination], then shuffle" (rule 701.23h: one
    /// search for all of them): up to one card for each filter, each
    /// chosen card matching a different one.
    pub fn search_library_for_each(
        filters: Vec<ObjectFilter>,
        destination: CardDestination,
    ) -> Effect {
        let any = ObjectFilter::in_zone(crate::target::FilterZone::Any).any_of(filters.clone());
        Effect::Search {
            shuffle: true,
            filter: any,
            max: Amount::Fixed(filters.len() as i32),
            together: vec![crate::target::Together::EachMatchesADifferent(filters)],
            destination,
        }
    }
    /// "Each player searches their library for [a card], puts it [there],
    /// then shuffles", or finds it another way (`find`: a `Search` or a
    /// `ChooseCards`). Rules 101.4, 608.2e, 701.23i: each of `players` in
    /// APNAP order finds theirs, which are set aside unseen (101.4a), then
    /// they all move at the same time, then each shuffles.
    pub fn each_player_finds(players: PlayerRef, find: Effect) -> Effect {
        Effect::found_together(players, find, |find| find, None)
    }
    /// `each_player_finds` for "each player [who ...] may": `who` says which
    /// of them, and only those who searched shuffle.
    pub fn each_player_may_find(
        players: PlayerRef,
        who: Option<Condition>,
        find: Effect,
    ) -> Effect {
        let searched = Condition::Happened {
            event: EventFilter::new(EventKind::Searched)
                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
            window: Window::ThisResolution,
        };
        let may = |find| {
            let may = Effect::Optional {
                effect: Box::new(find),
            };
            match who {
                Some(who) => Effect::when(who, may),
                None => may,
            }
        };
        Effect::found_together(players, find, may, Some(searched))
    }
    fn found_together(
        players: PlayerRef,
        mut find: Effect,
        each: impl FnOnce(Effect) -> Effect,
        shuffles_if: Option<Condition>,
    ) -> Effect {
        let (destination, then_shuffle, any_card) = match &mut find {
            Effect::Search {
                filter,
                together,
                destination,
                shuffle,
                ..
            } => (
                std::mem::replace(destination, CardDestination::Stay),
                std::mem::replace(shuffle, false),
                crate::engine::resolve::is_any_card(filter, together),
            ),
            Effect::ChooseCards {
                filter,
                together,
                destination,
                rest,
                ..
            } => {
                let shuffle = *rest == RestDestination::ShuffleLibrary;
                if shuffle {
                    *rest = RestDestination::Stay;
                }
                (
                    std::mem::replace(destination, CardDestination::Stay),
                    shuffle,
                    crate::engine::resolve::is_any_card(filter, together),
                )
            }
            other => panic!("not an effect that finds cards: {other:?}"),
        };
        let found = || Objects::named("found");
        let mut steps = vec![Effect::ForEachPlayer {
            players,
            effect: Box::new(each(find).joining("found")),
        }];
        match destination {
            CardDestination::Hand => {
                // Rule 701.20a: cards with a stated quality are revealed.
                if !any_card {
                    steps.push(Effect::Reveal(found()));
                }
                steps.push(Effect::ReturnToHand(found()));
            }
            CardDestination::TopOfLibrary => steps.push(Effect::PutIntoLibrary {
                what: found(),
                position: LibraryPosition::Top,
            }),
            CardDestination::Battlefield | CardDestination::BattlefieldTapped => {
                steps.push(Effect::PutOntoBattlefield {
                    what: found(),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: destination == CardDestination::BattlefieldTapped,
                    counters: vec![],
                });
            }
            other => panic!("cards aren't put there together: {other:?}"),
        }
        if then_shuffle {
            let shuffle = Effect::Shuffle {
                player: PlayerRef::ThatPlayer,
            };
            steps.push(Effect::ForEachPlayer {
                players,
                effect: Box::new(match shuffles_if {
                    Some(searched) => Effect::when(searched, shuffle),
                    None => shuffle,
                }),
            });
        }
        Effect::seq(steps)
    }
    /// This search without its "then shuffle" (rule 701.24a), for a card
    /// that shuffles once after searching several times ("repeat this
    /// process ... If you search your library this way, shuffle"). Only for
    /// an `Effect::Search`.
    pub fn without_shuffle(self) -> Effect {
        match self {
            Effect::Search {
                filter,
                max,
                together,
                destination,
                ..
            } => Effect::Search {
                filter,
                max,
                together,
                destination,
                shuffle: false,
            },
            other => panic!("without_shuffle on a non-search effect: {other:?}"),
        }
    }
    /// "You win the game" (rule 104.2b).
    pub fn win_the_game() -> Effect {
        Effect::WinGame {
            player: PlayerRef::Controller,
        }
    }
    pub fn exile(what: Objects) -> Effect {
        Effect::Exile {
            what,
            until_source_leaves: false,
        }
    }
    /// "[Objects] [have / get] base power and toughness P/T [until end of
    /// turn]" (rule 613.4b).
    pub fn set_base_power_toughness(
        what: Objects,
        power: Amount,
        toughness: Amount,
        until_end_of_turn: bool,
    ) -> Effect {
        Effect::SetBasePowerToughness {
            what,
            power: Some(power),
            toughness: Some(toughness),
            until_end_of_turn,
        }
    }
    /// "[Its] base power becomes P [until end of turn]" (rule 613.4b): the
    /// base toughness is left alone.
    pub fn set_base_power(what: Objects, power: Amount, until_end_of_turn: bool) -> Effect {
        Effect::SetBasePowerToughness {
            what,
            power: Some(power),
            toughness: None,
            until_end_of_turn,
        }
    }
    /// "Counter target spell" (rule 701.6a), the target at `target`.
    /// "[Effect]. You may repeat this process any number of times" (rule
    /// 608.2c): `Effect::MayRepeat`.
    pub fn may_repeat(effect: Effect) -> Effect {
        Effect::MayRepeat {
            effect: Box::new(effect),
            pay: None,
        }
    }

    /// On a `MayRepeat`: "you may pay [cost]. If you do, repeat this
    /// process"; any other effect is unchanged.
    pub fn paying(mut self, cost: ResolutionCost) -> Effect {
        if let Effect::MayRepeat { pay, .. } = &mut self {
            *pay = Some(cost);
        }
        self
    }

    /// "Remove up to N counters from [these objects]" (rule 122.1;
    /// `u32::MAX`: "any number of counters"): `Effect::RemoveUpToCounters`.
    pub fn remove_up_to_counters(from: Objects, max: u32) -> Effect {
        Effect::RemoveUpToCounters {
            from,
            max: Amount::Fixed(i32::try_from(max).unwrap_or(i32::MAX)),
        }
    }

    pub fn counter(target: impl Into<Objects>) -> Effect {
        Effect::Counter {
            target: target.into(),
            exile_instead: None,
        }
    }
}

/// Rule 118.9: an alternative cost a resolving effect lets a card be cast
/// for, rather than its mana cost (`Effect::CastIfAble::cost`): "by paying
/// [cost] rather than its mana cost" (miracle, 702.94a), "by discarding a
/// card rather than paying its mana cost".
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
pub struct OfferedCost {
    /// The alternative cost the spell is cast with (`Payment::alternative`):
    /// `Miracle` for a miracle trigger's, `Offered` for any other.
    pub alternative: crate::action::AlternativeCost,
    /// The mana paid rather than the mana cost ({0} for none).
    #[serde(default)]
    pub mana: ManaCost,
    /// Its parts that aren't mana, paid like additional costs, the objects
    /// they need named in the payment ("discard a card":
    /// `Cost::DiscardCard`, `AdditionalCost::Discard`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub other: Vec<crate::ability::Cost>,
    /// "Its suspend cost": the card's own cost for that keyword, in place of
    /// `mana` and `other`, read as the card is offered; a card without one
    /// isn't. (`Suspend` is the only keyword read so far: any other finds no
    /// cost.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub its: Option<crate::ability::KeywordAbility>,
    /// Rule 107.3a: the least X that may be chosen for it ("Suspend
    /// X—{X}{R}. X can't be 0").
    #[serde(default, skip_serializing_if = "is_zero")]
    pub min_x: u32,
    /// "By paying [mana] in addition to its other costs" (rule 118.8): not
    /// an alternative cost; the mana is added to whatever it costs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_addition: bool,
    /// The mana, when it's derived from the mana cost of the half or face
    /// that is cast (rules 709.3a, 712.11b); `mana` is then the first's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by_face: Option<crate::ability::KeywordCost>,
}

impl OfferedCost {
    /// "By paying its [keyword] cost" (miracle 702.94a, madness 702.35a).
    pub fn keyword(alternative: crate::action::AlternativeCost, mana: ManaCost) -> OfferedCost {
        OfferedCost {
            alternative,
            mana,
            other: vec![],
            its: None,
            min_x: 0,
            in_addition: false,
            by_face: None,
        }
    }

    /// "Pay its suspend cost rather than its mana cost" (rules 118.9,
    /// 702.62a).
    pub fn its_suspend_cost() -> OfferedCost {
        OfferedCost {
            its: Some(crate::ability::KeywordAbility::Suspend),
            ..OfferedCost::rather_than_mana_cost(vec![])
        }
    }

    /// The cost as it's offered for `card`: a keyword's (`its`) read from
    /// the card's abilities now; `None` if it has none.
    pub(crate) fn offered_for(
        &self,
        s: &crate::state::GameState,
        card: crate::ids::ObjectId,
    ) -> Option<OfferedCost> {
        match self.its {
            None => Some(self.clone()),
            Some(crate::ability::KeywordAbility::Suspend) => {
                let cost = crate::mechanics::suspend::suspend_cost(s, card)?;
                Some(OfferedCost {
                    mana: cost.cost,
                    other: vec![],
                    its: None,
                    min_x: u32::from(cost.count.is_none()),
                    alternative: self.alternative,
                    in_addition: false,
                    by_face: None,
                })
            }
            Some(_) => None,
        }
    }

    /// Whether it's the same whichever card is cast for it, with nothing to
    /// choose: not the card's own cost, nor one that names objects (a card
    /// can't be discarded to cast itself, rule 601.2a).
    pub(crate) fn asks_the_same_of_each(&self) -> bool {
        self.its.is_none()
            && self.by_face.is_none()
            && self.other.iter().all(|c| {
                matches!(
                    c,
                    crate::ability::Cost::PayLife(_) | crate::ability::Cost::PayLifeAmount(_)
                )
            })
    }

    /// "You may cast it by paying [mana] in addition to its other costs"
    /// (rule 118.8).
    pub fn in_addition(mana: &str) -> OfferedCost {
        OfferedCost {
            alternative: crate::action::AlternativeCost::Offered,
            mana: ManaCost::parse(mana).expect("bad mana cost"),
            other: vec![],
            its: None,
            min_x: 0,
            in_addition: true,
            by_face: None,
        }
    }

    /// "You may cast it by [costs] rather than paying its mana cost" (rule
    /// 118.9): the costs, mana among them.
    pub fn rather_than_mana_cost(costs: Vec<crate::ability::Cost>) -> OfferedCost {
        let mut mana = ManaCost::default();
        let mut other = vec![];
        for c in costs {
            match c {
                crate::ability::Cost::Mana(m) => mana.symbols.extend(m.symbols),
                c => other.push(c),
            }
        }
        OfferedCost {
            alternative: crate::action::AlternativeCost::Offered,
            mana,
            other,
            its: None,
            min_x: 0,
            in_addition: false,
            by_face: None,
        }
    }
}

/// An `OfferedCost`, or the plain miracle `ManaCost` saved states had there
/// before it was one.
#[derive(Deserialize)]
#[serde(untagged)]
enum OfferedOrManaCost {
    Offered(OfferedCost),
    Mana(ManaCost),
}

pub(crate) fn offered_or_mana_cost<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<OfferedCost>, D::Error> {
    Ok(
        Option::<OfferedOrManaCost>::deserialize(d)?.map(|c| match c {
            OfferedOrManaCost::Offered(c) => c,
            OfferedOrManaCost::Mana(mana) => {
                OfferedCost::keyword(crate::action::AlternativeCost::Miracle, mana)
            }
        }),
    )
}

/// An `Amount`, or a plain number meaning `Amount::Fixed` (the form of
/// fields that were numbers before they became amounts, in saved states).
#[derive(Deserialize)]
#[serde(untagged)]
enum AmountOrNumber {
    Number(i32),
    Amount(Amount),
}

impl From<AmountOrNumber> for Amount {
    fn from(a: AmountOrNumber) -> Amount {
        match a {
            AmountOrNumber::Number(n) => Amount::Fixed(n),
            AmountOrNumber::Amount(a) => a,
        }
    }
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

/// `Amount::Aggregate::what`, or a save from when `DistinctSubtypes` named
/// no card type (it counted planeswalker types, its one use).
fn aggregate_or_saved<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Aggregate, D::Error> {
    #[derive(Deserialize)]
    enum Saved {
        DistinctSubtypes,
    }
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum AggregateOrSaved {
        Aggregate(Aggregate),
        Saved(Saved),
    }
    Ok(match AggregateOrSaved::deserialize(d)? {
        AggregateOrSaved::Aggregate(a) => a,
        AggregateOrSaved::Saved(Saved::DistinctSubtypes) => {
            Aggregate::DistinctSubtypes(CardType::Planeswalker)
        }
    })
}

/// `Effect::CopySpell::spells`, or the target index it replaced.
fn objects_or_target_index<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Objects, D::Error> {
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
fn attached_to_or_objects<'de, D: serde::Deserializer<'de>>(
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

fn one_card() -> u32 {
    1
}

fn is_one_card(n: &u32) -> bool {
    *n == 1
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

pub(crate) fn amount_or_number<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Amount, D::Error> {
    AmountOrNumber::deserialize(d).map(Amount::from)
}

/// An optional `Amount`, read from a plain number as `amount_or_number`
/// does (saves from before it was optional have one).
fn optional_amount_or_number<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Amount>, D::Error> {
    Option::<AmountOrNumber>::deserialize(d).map(|a| a.map(Amount::from))
}

impl Effect {
    /// "This creature loses this ability and becomes an Aura enchantment
    /// with enchant creature. Attach it to target creature. You may pay
    /// [cost] to end this effect." (rules 613.1d, 205.1a, 116.2c). It stays
    /// the object it was; when the effect ends it's a creature again, which
    /// can't be attached (704.5p).
    pub fn become_aura_until_paid(cost: crate::mana::ManaCost) -> Effect {
        Effect::Sequence(vec![
            Effect::MayPayToEnd {
                effect: Box::new(Effect::Continuous {
                    what: Objects::This,
                    kind: crate::state::ContinuousEffectKind::Characteristics(
                        CharacteristicChanges {
                            set_types: Some(vec![crate::card::CardType::Enchantment]),
                            set_subtypes: Some(vec!["Aura".into()]),
                            lose_this_ability: true,
                            add_abilities: vec![crate::ability::Ability::Enchant(
                                ObjectFilter::creature(),
                            )],
                            ..Default::default()
                        },
                    ),
                    until_end_of_turn: false,
                }),
                cost,
            },
            Effect::Attach {
                what: Objects::This,
                to: Objects::Target(0),
            },
        ])
    }
}

impl CharacteristicChanges {
    /// Whether it sets subtypes to a chosen type, the first or the second.
    pub(crate) fn sets_chosen_type(&self) -> bool {
        self.set_chosen_type || self.set_second_chosen_type
    }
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

pub(crate) fn option_amount_or_number<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Amount>, D::Error> {
    Option::<AmountOrNumber>::deserialize(d).map(|a| a.map(Amount::from))
}
