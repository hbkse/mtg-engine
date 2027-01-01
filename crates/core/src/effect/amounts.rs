//! Numbers in an effect, counted or chosen (rules 107.3, 608.2h).

use super::{Condition, Objects, PlayerRef, player_counters_or_poison};
use crate::card::CardType;
use crate::event::{EventFilter, EventKind, EventPredicate, Window};
use crate::name::Name;
use crate::object::CounterKind;
use crate::target::{FilterZone, ObjectFilter, Predicate, SourceRelation};
use crate::walk;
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

impl From<i32> for Amount {
    fn from(n: i32) -> Self {
        Amount::Fixed(n)
    }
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

pub(crate) fn amount_or_number<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Amount, D::Error> {
    AmountOrNumber::deserialize(d).map(Amount::from)
}

/// An optional `Amount`, read from a plain number as `amount_or_number`
/// does (saves from before it was optional have one).
pub(super) fn optional_amount_or_number<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Amount>, D::Error> {
    Option::<AmountOrNumber>::deserialize(d).map(|a| a.map(Amount::from))
}

pub(crate) fn option_amount_or_number<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Amount>, D::Error> {
    Option::<AmountOrNumber>::deserialize(d).map(|a| a.map(Amount::from))
}
