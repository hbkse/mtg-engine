//! What cards are and do, as tables: small values, and places in the table's
//! lists for the larger ones.
use std::collections::HashMap;

pub mod ty {
    pub const CREATURE: u8 = 1;
    pub const LAND: u8 = 2;
    pub const INSTANT: u8 = 4;
    pub const SORCERY: u8 = 8;
    pub const ARTIFACT: u8 = 16;
    pub const ENCHANTMENT: u8 = 32;
    pub const PLANESWALKER: u8 = 64;
    pub const PERMANENT: u8 = CREATURE | LAND | ARTIFACT | ENCHANTMENT | PLANESWALKER;
}

pub mod sup {
    pub const BASIC: u8 = 1;
    pub const LEGENDARY: u8 = 2;
}

macro_rules! keywords {
    ($($name:ident = $bit:expr),* $(,)?) => {
        pub mod kw { $(#[allow(non_upper_case_globals)] pub const $name: u32 = 1 << $bit;)* }
        pub(crate) fn keyword(name: &str) -> Option<u32> {
            match name { $(stringify!($name) => Some(kw::$name),)* _ => None }
        }
    };
}
keywords! {
    Flying = 0, Vigilance = 1, Trample = 2, Lifelink = 3, Deathtouch = 4, FirstStrike = 5,
    DoubleStrike = 6, Haste = 7, Reach = 8, Menace = 9, Defender = 10, Flash = 11,
    Indestructible = 12, Hexproof = 13, Changeling = 14,
}

/// What else holds of an object, by its own text or because an effect says so.
pub mod rule {
    pub const CANT_ATTACK: u32 = 1;
    pub const CANT_BLOCK: u32 = 1 << 1;
    pub const CANT_BE_BLOCKED: u32 = 1 << 2;
    pub const MUST_ATTACK: u32 = 1 << 3;
    pub const DOESNT_UNTAP: u32 = 1 << 4;
    pub const UNCOUNTERABLE: u32 = 1 << 5;
    /// Exiled, or shuffled into its owner's library, instead of being put
    /// into a graveyard.
    pub const EXILED_INSTEAD: u32 = 1 << 6;
    pub const SHUFFLED_INSTEAD: u32 = 1 << 7;
    /// Damage prevented: combat damage it would be dealt or deal, and
    /// noncombat damage it would be dealt.
    pub const NO_COMBAT_DAMAGE_TO: u32 = 1 << 8;
    pub const NO_COMBAT_DAMAGE_BY: u32 = 1 << 9;
    pub const NO_OTHER_DAMAGE_TO: u32 = 1 << 10;
    /// Protection from everything.
    pub const PROTECTED: u32 = 1 << 11;
    pub const MUST_BE_BLOCKED: u32 = 1 << 12;
    /// Discarded by an opponent's effect: put onto the battlefield instead.
    pub const ENTERS_IF_DISCARDED: u32 = 1 << 13;
    pub const NO_ACTIVATING: u32 = 1 << 14;
    /// Attacks as though it didn't have defender.
    pub const IGNORES_DEFENDER: u32 = 1 << 15;
    /// A planeswalker that stays on the battlefield without loyalty.
    pub const NEEDS_NO_LOYALTY: u32 = 1 << 16;
    /// No more than one creature can attack it each combat.
    pub const ONE_ATTACKER: u32 = 1 << 17;
    /// Assigns combat damage equal to its toughness rather than its power.
    pub const BY_TOUGHNESS: u32 = 1 << 18;
    /// Assigns combat damage as though its power were positive.
    pub const AS_POSITIVE: u32 = 1 << 19;
    pub const CANT_BE_COPIED: u32 = 1 << 20;
    /// A player keeps only the newest of these on a permanent (704.5z).
    pub const ROLE: u32 = 1 << 21;
}

/// Mana a cost takes: of each colour (WUBRG, then colourless), of either of
/// two colours, and any.
#[derive(Copy, Clone, Default, Debug, PartialEq)]
pub struct Cost {
    pub pips: [u8; 6],
    pub generic: u8,
    /// So many symbols of either colour in the set.
    pub hybrid: (u8, u8),
    /// How many {X}.
    pub x: u8,
    /// A symbol for each of these colours is paid with one mana of it or two
    /// of any (107.4e); and so many more of the first of them.
    pub mono: u8,
    pub monos: u8,
    /// So much of what it costs less is left for those two.
    pub off: u8,
    /// The colours with pips.
    pub mask: u8,
    /// Without {X}, and with two mana for each of `mono`.
    pub total: u8,
}

/// Places in the table's lists.
pub type F = u16;
pub type N = u16;
pub type C = u16;

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Who {
    Any,
    You,
    Opponent,
    /// The player who is this target.
    Target(u8),
    /// The one an instruction for each player is about.
    That,
    /// The player the triggering event is about.
    Triggering,
    /// Dealt combat damage by the source this turn.
    DealtDamage,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum In {
    Any,
    Battlefield,
    Stack,
    Graveyard,
    Hand,
    Library,
    Exile,
}

/// What an object is to the source of an ability, or its state.
pub mod is {
    pub const ITSELF: u32 = 1;
    pub const TAPPED: u32 = 1 << 1;
    pub const ATTACKING: u32 = 1 << 2;
    pub const IN_COMBAT: u32 = 1 << 3;
    pub const TOKEN: u32 = 1 << 4;
    /// What the source is attached to.
    pub const HOST: u32 = 1 << 5;
    pub const CHOSEN_TYPE: u32 = 1 << 6;
    pub const CHOSEN_COLOR: u32 = 1 << 7;
    pub const CHOSEN_NAME: u32 = 1 << 8;
    /// Among what the instruction so named did.
    pub const NAMED: u32 = 1 << 9;
    /// The object the effect is being applied to.
    pub const AFFECTED: u32 = 1 << 10;
    pub const TARGETS_IT: u32 = 1 << 11;
    pub const DAMAGED_BY_IT: u32 = 1 << 12;
    pub const SINGLE_TARGET: u32 = 1 << 13;
    pub const NEW_HERE: u32 = 1 << 14;
    pub const GRANTER: u32 = 1 << 15;
    pub const P1_COUNTER: u32 = 1 << 16;
    /// {X} in its mana cost.
    pub const HAS_X: u32 = 1 << 17;
    pub const TARGET: u32 = 1 << 18;
    pub const NAMED_AS_TARGET: u32 = 1 << 19;
    pub const TOP: u32 = 1 << 20;
    /// Cast from a hand, or being cast from one.
    pub const FROM_HAND: u32 = 1 << 21;
    pub const PREPARED: u32 = 1 << 22;
    /// Since it entered.
    pub const DEALT_COMBAT_DAMAGE: u32 = 1 << 23;
    /// Exiled with the source.
    pub const HELD: u32 = 1 << 24;
    /// Its toughness is greater than its power.
    pub const TOUGHER: u32 = 1 << 25;
    /// Declared an attacker this turn.
    pub const ATTACKED: u32 = 1 << 26;
    /// What the ability triggered on.
    pub const TRIGGERING: u32 = 1 << 27;
    /// With a counter of any kind.
    pub const ANY_COUNTER: u32 = 1 << 28;
    pub const MULTICOLORED: u32 = 1 << 29;
    /// Those that are about the object alone, whoever asks.
    pub const BY_ITSELF: u32 = TAPPED
        | ATTACKING
        | IN_COMBAT
        | TOKEN
        | NEW_HERE
        | P1_COUNTER
        | FROM_HAND
        | PREPARED
        | DEALT_COMBAT_DAMAGE
        | TOUGHER
        | ATTACKED;
}

/// Which objects something is about; everything stated must hold.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Filter {
    pub zone: In,
    pub controller: Who,
    pub owner: Who,
    /// One of these types, if any are stated.
    pub types: u8,
    pub not_types: u8,
    pub supers: u8,
    pub not_supers: u8,
    pub colors: u8,
    pub not_colors: u8,
    pub is: u32,
    pub isnt: u32,
    pub kw: u32,
    pub not_kw: u32,
    pub subtypes: u128,
    pub not_subtypes: u128,
    pub power: (i32, i32),
    pub toughness: (i32, i32),
    pub mana_value: (i32, i32),
    /// Its bounds, when they're worked out.
    pub mana_value_of: (Option<Num>, Option<Num>),
    pub name: Option<u16>,
    /// With a counter of its own kind.
    pub own: Option<u8>,
    /// A spell with one of these among its targets, or this player.
    pub targets: Option<F>,
    pub targets_player: Option<Who>,
    /// Attacking this player, or, if so stated, a planeswalker they control.
    pub attacks: Option<(Who, bool)>,
    /// One of these filters, if any: the first one, and how many.
    pub any_of: (F, u8),
}

pub const SAME: Filter = Filter {
    zone: In::Battlefield,
    controller: Who::Any,
    owner: Who::Any,
    types: 0,
    not_types: 0,
    supers: 0,
    not_supers: 0,
    colors: 0,
    not_colors: 0,
    is: 0,
    isnt: 0,
    kw: 0,
    not_kw: 0,
    subtypes: 0,
    not_subtypes: 0,
    power: (i32::MIN, i32::MAX),
    toughness: (i32::MIN, i32::MAX),
    mana_value: (i32::MIN, i32::MAX),
    mana_value_of: (None, None),
    name: None,
    own: None,
    targets: None,
    targets_player: None,
    attacks: None,
    any_of: (0, 0),
};

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Target {
    /// Any target (115.4).
    Any,
    Player(Who),
    PlayerOrPlaneswalker,
    Object(F),
    /// A spell or ability with a single target.
    OneTarget,
    /// An activated or triggered ability.
    Ability,
    /// The same, or such a spell.
    SpellOrAbility(F),
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Spec {
    pub what: Target,
    pub optional: bool,
    /// One instance of the word "target" with the one before it, so it can't
    /// be the same thing (115.3).
    pub same_word: bool,
    /// Controlled by another player than the first target.
    pub other_controller: bool,
    /// In the same graveyard as the first target.
    pub same_zone: bool,
    /// Attached to the first target.
    pub attached: bool,
    /// Asked for only if the spell was kicked, or only if it wasn't.
    pub kicked: Option<bool>,
    pub any_number: bool,
    /// {X} of them at most.
    pub up_to_x: bool,
    /// Divided among any number of targets: how much in all.
    pub divided: u8,
    /// Each for a card type of its own.
    pub per_type: bool,
}

/// One object.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum One {
    This,
    Target(u8),
    Triggering,
    /// The one the effect is being applied to.
    Affected,
    /// What was sacrificed for the cost, or exiled from a hand.
    Paid,
    /// What the instruction so named did.
    Named,
}

/// What an instruction is done to.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Sel {
    This,
    Target(u8),
    EachTarget,
    /// The object the ability triggered on.
    Triggering,
    /// The player it triggered on.
    TriggeringPlayer,
    Each(F),
    Named,
    /// What this is attached to.
    Host,
    /// What this exiled.
    Held,
    /// As `One::Paid`.
    Paid,
    You,
    EachOpponent,
    EachPlayer,
    /// The controller of this target.
    ControllerOf(u8),
    /// The controller of the object the ability triggered on.
    ControllerOfTriggering,
    OwnerOf(u8),
    /// Each player who said they'd do it.
    WhoDoes,
    That,
    Nothing,
}

/// Kinds of counter that mean something by the rules (122.1h, 122.1a), by
/// their place in `Table::counters`.
pub const FINALITY: u8 = 0;
pub const MINUS: u8 = 1;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Counter {
    /// +1/+1.
    P1,
    Stun,
    Loyalty,
    /// `FINALITY`, `MINUS`, or a kind that means something only to the card
    /// that uses it. An object holds one of these kinds.
    Own(u8),
}

/// What happened this turn.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Log {
    /// Declared an attacker.
    Attacked,
    LifeGained,
    LifeLost,
    /// Creatures died, whoever controlled them.
    Died,
    Scried,
    Surveilled,
    Drew,
    /// Cards put into the player's graveyard from their library.
    Milled,
    Discarded,
    /// Spells cast, and the noncreature ones among them.
    Cast,
    CastNoncreature,
    /// Instants and sorceries.
    CastSpells,
    /// Those of these colours.
    CastColored(u8),
    /// Loyalty abilities activated.
    Loyalty,
    /// Noncombat damage dealt to the player.
    Burned,
    /// Cards of the player's left their graveyard, creatures they controlled
    /// died, and cards were exiled, whosever.
    LeftGraveyard,
    Lost,
    Exiled,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Num {
    Fixed(i32),
    X,
    /// The amount of the triggering event.
    Event,
    /// How many times the target was chosen (601.2d).
    Listings,
    Count(F),
    TotalPower(F),
    TotalToughness(F),
    GreatestPower(F),
    GreatestToughness(F),
    GreatestManaValue(F),
    DistinctNames(F),
    DistinctManaValues(F),
    DistinctPowers(F),
    BasicLandTypes(F),
    CardTypes(F),
    DistinctColors(F),
    /// Different subtypes that planeswalkers have.
    PlaneswalkerTypes(F),
    TotalCounters(F, Counter),
    Power(One),
    Toughness(One),
    ManaValue(One),
    Colors(One),
    /// Of its card, whatever it is where it went.
    CardManaValue(One),
    Counters(One, Counter),
    /// Mana spent to cast it, the colours of that, and its {X}.
    Spent(One),
    Hues(One),
    XOf(One),
    /// How many spells were cast before this one this turn.
    CastBefore(One),
    Life(Sel),
    /// Over the starting life total.
    LifeOverStart,
    ThisTurn(Log, Who),
    LastTurn(Log, Who),
    /// What the instruction so named did, and the excess damage it dealt.
    Named,
    Excess,
    /// How many were exiled from the battlefield this way.
    Exiled,
    Resolutions,
    Times(N, i32),
    Plus(N, i32),
    Minus(N, N),
    /// Two to the power of it.
    Power2(N),
    /// Divided by so much, rounded down.
    Over(N, i32),
    IfElse(C, N, N),
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Cond {
    AtLeast(Num, i32),
    Equals(Num, i32),
    YourTurn,
    InCombat,
    Kicked,
    YouCastIt,
    CastFromHand,
    CastFromGraveyard,
    Matches(One, F),
    /// You sacrificed something to the instruction so named.
    Sacrificed,
    /// What the instruction so named moved is on top of its library.
    OnTop,
    /// Counters were put on it this turn by its controller.
    Grew,
    /// They drew a card as this resolved.
    DrewNow,
    Not(C),
    Both(C, C),
    Either(C, C),
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Place {
    Hand,
    Graveyard,
    Exile,
    Top,
    Battlefield,
    BattlefieldTapped,
    /// Exiled with the source.
    Held,
    /// Where it is.
    There,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Rest {
    Stay,
    Graveyard,
    /// On the bottom of the library in a random order, or as they lie.
    Bottom,
    BottomAsTheyLie,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum From {
    /// So many from the top of your library.
    Top(Num),
    Graveyard,
    HandOf(u8),
    Hand,
    /// What the instruction so named did it to.
    Named,
}

/// How long an effect lasts.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub enum End {
    #[default]
    Never,
    Turn,
    /// Until its controller's next turn.
    YourTurn,
    /// Until the next turn of this player.
    TurnOf(u8),
    /// Until `One::Paid` is cast; and that is this object.
    Cast,
    CastOf(u8, u8),
}

/// How permission to play a card lasts.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Until {
    EndOfTurn,
    EndOfYourNextTurn,
    /// As long as it stays where it is.
    There,
}

/// What a card that is put onto the battlefield enters with.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Entry {
    pub owner_controls: bool,
    pub tapped: bool,
    pub p1: u8,
    /// Of its own kind.
    pub own: Option<(u8, Num)>,
    pub change: Option<u16>,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Op {
    /// Skips so many instructions unless the condition holds.
    If(Cond, u16),
    Skip(u16),
    /// "You may": skips so many instructions if they don't.
    May(u16),
    /// The player may pay; skips so many instructions if they don't.
    Pay(Sel, u16, u16),
    /// Which player the next instructions are about.
    That(Sel),
    /// Starts, and ends, what `Named` is about.
    Name,
    Named,
    Damage {
        from: One,
        to: Sel,
        n: Num,
    },
    /// So much to each target in turn, at once.
    DamageEach([i32; 3]),
    Destroy(Sel),
    Exile(Sel),
    /// Until the source leaves the battlefield.
    ExileUntil(Sel),
    ExileTop(Sel, Num),
    /// From the top of your library until those have this mana value in all.
    ExileUntilValue(Num),
    /// The same until there's one of these.
    ExileUntilFound(F),
    ToHand(Sel),
    ToGraveyard(Sel),
    Counter(Sel),
    Tap(Sel),
    Untap(Sel),
    /// Up to so many lands.
    UntapLands(u8),
    Draw(Sel, Num),
    Discard(Sel, Num),
    DiscardAtRandom(Sel, Num),
    DiscardHand(Sel),
    /// Any number of cards.
    DiscardAny(Sel),
    Mill(Sel, Num),
    Gain(Sel, Num),
    Lose(Sel, Num),
    Poison(Sel, u8),
    Scry(Num),
    Surveil(Num),
    Pump(Sel, Num, Num),
    Change(Sel, u16, End),
    /// Its base power and toughness become these this turn (613.4b).
    Size(Sel, Num, Num),
    /// These rules hold for it this turn.
    Rules(Sel, u32),
    /// Creatures you control must be blocked this turn if able.
    MustBlockYours,
    NoMaxHand,
    /// You may play another land this turn.
    AnotherLand,
    /// You may activate loyalty abilities of these any time this turn.
    LoyaltyAnyTime(F),
    /// The next spell you cast this turn can't be countered.
    NextUncounterable,
    /// Each of them may; `Sel::WhoDoes` are those who will.
    EachMay(Sel),
    /// Its controller chooses one of so many ways to go on, each after
    /// skipping so many instructions.
    Branch(u8, [u8; 4]),
    /// The spell's controller chooses a creature type.
    ChooseType,
    /// The name of a land card is chosen for the source.
    ChooseLandName,
    Counters(Sel, Counter, Num),
    /// It gets the counters the source had as it left the battlefield.
    ItsCounters(Sel),
    /// So many are moved from the source onto it.
    MoveCounters(Sel, Counter, Num),
    Uncounter(Counter, u8),
    /// Up to so many counters are removed from it, of any kind.
    UncounterAny(One, u8),
    /// Doubles its +1/+1 counters, or those of every kind.
    Double(Sel, bool),
    Tokens {
        card: u16,
        n: Num,
        of: Sel,
        tapped: bool,
    },
    /// Tokens that are copies of it, with the change, if any (707.9).
    Copies {
        of: Sel,
        n: Num,
        except: u16,
        by: Sel,
    },
    Enter(Sel, u16),
    MayPlay {
        what: Sel,
        choose: bool,
        until: Until,
        cast_only: bool,
        /// With mana of any type; and exiled when it would be put into a
        /// graveyard after.
        any_mana: bool,
        exiled: bool,
        /// The owner of each may, not you.
        owners: bool,
    },
    Flashback(Sel),
    Choose {
        from: From,
        what: F,
        min: u8,
        max: u8,
        to: Place,
        rest: Rest,
    },
    Search {
        what: F,
        max: Num,
        must: bool,
        /// With different names.
        apart: bool,
        to: Place,
    },
    RevealUntil {
        of: Sel,
        what: F,
        to: Place,
        rest: Rest,
    },
    /// Five cards in a face-down and a face-up pile; an opponent chooses one
    /// for your hand, and the other goes to the graveyard.
    Piles(u8),
    Attach(One),
    Fight(One, One),
    Sacrifice(Sel, F, Num),
    SacrificeThese(Sel),
    /// You choose so many of these; what comes after calls them what the
    /// instruction is named.
    Pick(F, Num, bool),
    /// The same, chosen by that player.
    PickBy(Sel, F, Num),
    /// Becomes prepared, or unprepared (723.3a-b).
    Prepare(Sel),
    Unprepare(Sel),
    /// That player keeps one permanent of each type and sacrifices the rest.
    KeepOneOfEach,
    Shuffle(Sel),
    PutOnTop(Sel),
    PutOnBottom(Sel),
    /// Those on top of their owner's library, in an order you choose.
    PutOnTopInOrder(Sel),
    /// So many from the top of your library on the bottom, as they lie.
    TopToBottom(Num),
    TopOrBottom(Sel),
    Control(Sel, Sel, bool),
    Emblem(u16),
    /// This text happens at the beginning of the next end step. What it's
    /// about is this, if stated, and otherwise what this is about.
    Delay(u16, Option<One>),
    /// This text happens at the beginning of your next main phase.
    DelayToMain(u16),
    /// {X} is this from here on.
    SetX(Num),
    /// Exiles the spell. The first time you resolve one with its name, this
    /// ability is there for the rest of the game, about the exiled card.
    Paradigm(u8, u16),
    /// You may cast a copy of the card the source exiled, for free (707.12).
    CastCopyOf,
    /// This text happens when you next cast an instant or sorcery spell this
    /// turn.
    Watch(u16),
    CopySpell(Num),
    CastNamed,
    /// Copies of cards the instruction so named exiled may be cast for free,
    /// with a mana value of so much in all.
    CastCopies(u8),
    /// You may cast the card the instruction so named exiled.
    CastIt,
    /// You may cast this target for free; exiled, if so stated, when it would
    /// be put into a graveyard after.
    CastTarget(u8, bool),
    Retarget(u8),
    /// "When you do": this text triggers at once. What it's about is this, if
    /// stated, and otherwise what this is about.
    Reflexive(u16, Option<One>),
    Mana([u8; 6], bool),
    /// So much mana of this colour.
    ManaOf(u8, Num),
    /// You may cast one of the cards the instruction so named exiled, if
    /// it's one of these, for free.
    CastOne(F),
    /// You may cast the card it triggered on for this price.
    CastFor(u16),
    /// Copies this target; you may choose new targets for the copy, or it has
    /// the same.
    CopyTarget(u8, bool),
    /// A token of this card, an Aura, attached to that.
    TokenOn(u16, Sel),
    /// How many of so many coins come up heads (705).
    FlipCoins(Num),
    /// So many turns of theirs are skipped.
    SkipTurns(Sel, Num),
    /// On the bottom of the library in a random order.
    PutOnBottomAtRandom(Sel),
    /// One mana of a colour you choose.
    ManaAny,
    /// Mana only for such spells.
    ManaFor([u8; 6], F),
    /// Whenever you tap one of these for mana this turn, this too.
    TapsForMore(F, [u8; 6]),
    /// So many times (701.34a).
    Proliferate(Num),
    /// The source becomes a copy of it until end of turn.
    BecomeCopy(Sel),
    /// The "legend rule" doesn't apply to your permanents this turn.
    NoLegendRule,
    /// Damage can't be prevented this turn.
    Unpreventable,
    AnotherCombat,
    EndTurn,
    Win(Sel),
    LoseGame(Sel),
}

/// The text of a spell or ability, one mode of it if it's modal.
#[derive(Clone, Default, Debug)]
pub struct Text {
    pub targets: Box<[Spec]>,
    pub ops: Box<[Op]>,
    /// "If", as it triggers and as it resolves (603.4).
    pub condition: Option<Cond>,
    /// It asks how many times it has resolved this turn; an object has one
    /// such ability at most.
    pub counts: bool,
    /// {X} is part of what it can target.
    pub aims_by_x: bool,
}

/// What activating an ability, or a choice as something resolves, costs.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Price {
    pub mana: Cost,
    pub life: u8,
    /// {X} life.
    pub life_x: bool,
    pub tap: bool,
    pub sacrifice_this: bool,
    pub exile_this: bool,
    pub return_this: bool,
    pub discard_this: bool,
    pub sacrifice: Option<F>,
    /// So many of them, at least one.
    pub sacrifices: u8,
    /// So many of these, exiled.
    pub exile: Option<F>,
    pub exiles: u8,
    /// They're returned to their owners' hands instead.
    pub returns: bool,
    /// One of these chosen among those they control, or revealed from their
    /// hand (701.4a).
    pub behold: Option<F>,
    pub discard: u8,
    /// Of these.
    pub discard_of: Option<F>,
    pub tap_others: Option<(F, u8)>,
    pub crew: u8,
    pub remove: Option<(Counter, u8)>,
    pub put: Option<(Counter, u8)>,
    /// So many +1/+1 counters from among permanents.
    pub remove_from: Option<(F, u8)>,
    pub loyalty: Option<i8>,
    /// {X} loyalty counters are removed.
    pub minus_x: bool,
}

/// What the modes of a spell with `Card::mode_prices` are.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub enum Modes {
    /// Its own (700.2), some with costs.
    #[default]
    Own,
    /// The additional costs of which one is paid.
    Costs,
    /// So many Phyrexian mana symbols paid with life (107.4f).
    Life,
    /// Its text and that with "each" for "target" (702.96).
    Overload,
}

/// In `Op::Choose`: as many as {X}.
pub const AS_X: u8 = 255;

pub const NO_PRICE: Price = Price {
    mana: Cost {
        pips: [0; 6],
        generic: 0,
        hybrid: (0, 0),
        x: 0,
        mono: 0,
        monos: 0,
        off: 0,
        mask: 0,
        total: 0,
    },
    life: 0,
    life_x: false,
    tap: false,
    sacrifice_this: false,
    exile_this: false,
    return_this: false,
    discard_this: false,
    sacrifice: None,
    sacrifices: 0,
    exile: None,
    exiles: 0,
    returns: false,
    behold: None,
    discard: 0,
    discard_of: None,
    tap_others: None,
    crew: 0,
    remove: None,
    put: None,
    remove_from: None,
    loyalty: None,
    minus_x: false,
};

impl Default for Price {
    fn default() -> Self {
        NO_PRICE
    }
}

impl Price {
    /// Whether what has the ability must be there still to pay it.
    pub fn is_paid_by_this(&self) -> bool {
        self.tap
            || self.sacrifice_this
            || self.exile_this
            || self.return_this
            || self.remove.is_some()
            || self.put.is_some()
            || self.loyalty.is_some()
    }
}

#[derive(Clone, Debug)]
pub struct Activated {
    /// Its index among the definition's abilities.
    pub index: usize,
    pub price: Price,
    /// It costs so much less.
    pub less: Option<Num>,
    pub sorcery_speed: bool,
    pub from_graveyard: bool,
    pub from_hand: bool,
    /// A mana ability that does more than make mana: used when a player says
    /// so, and not to pay for something. It doesn't use the stack (605.3b).
    pub mana: bool,
    pub once_per_turn: bool,
    pub once_ever: bool,
    pub condition: Option<Cond>,
    pub text: u16,
}

/// What happens to a spell that such mana is spent on.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Rider {
    /// This text, of an ability that triggers on it.
    Copied(F, u16),
    Haste(F),
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Makes {
    /// So much mana of one of these colours.
    One(u8, Num),
    Chosen,
    /// So much of each.
    Fixed([u8; 6]),
}

/// Which abilities mana for some spells may be spent on too.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Abilities {
    None,
    /// Those of such cards.
    OfSuch,
    /// All, and anything else that costs mana.
    All,
}

#[derive(Clone, Debug)]
pub struct ManaAbility {
    pub index: usize,
    pub price: Price,
    pub makes: Makes,
    /// Only for these spells, and these abilities.
    pub only_for: Option<(F, Abilities)>,
    pub rider: Option<Rider>,
    pub once_per_turn: bool,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum When {
    Enters(F),
    Attacks(F),
    /// Attacks a player, and nothing else attacks.
    AttacksAlone(F),
    /// Some creatures attack the player.
    IsAttacked(Who),
    /// The player attacks with so many creatures or more.
    PlayerAttacks(Who, u8),
    Dies(F),
    /// The first, second, ... of its kind in a turn, if stated.
    Casts(Who, F, Option<(Log, u8)>),
    /// The first, second, ... time in a turn, if stated.
    GainsLife(Who, u8),
    LosesLife(Who),
    Draws(Who, u8),
    Discards(Who),
    /// The player discards one or more cards: not again while it waits to go
    /// on the stack (603.2c).
    DiscardsSome(Who),
    /// This is discarded.
    IsDiscarded,
    /// This becomes the target of a spell or ability an opponent controls.
    Targeted,
    Step(crate::state::Step, Who),
    /// Damage to a player: whose source, and combat damage or not, if stated.
    HitsPlayer(F, Option<bool>, Who),
    /// Deals combat damage, to anything.
    DealsCombatDamage(F),
    Taps(F),
    Untaps(F),
    Sacrificed(F),
    /// Counters of the kind are put on it, by the player.
    Counters(F, Counter, Who),
    Scries(Who),
    Surveils(Who),
    /// The player activates a loyalty ability.
    Loyalty(Who),
    /// Combat damage is dealt to the player, by any number of creatures.
    CombatDamageTo(Who),
    Blocks(F),
    /// Damage is dealt to it, by any number of sources at once.
    IsDealtDamage(F),
    /// One is put somewhere else from a graveyard.
    LeavesGraveyard(F),
}

impl When {
    /// Which kind of event it's about.
    pub fn kind(self) -> usize {
        use crate::state::Step;
        match self {
            When::Enters(_) => 0,
            When::Attacks(_) | When::AttacksAlone(_) => 1,
            When::PlayerAttacks(..) | When::IsAttacked(_) => 2,
            When::Dies(_) => 3,
            When::Casts(..) => 4,
            When::GainsLife(..) => 5,
            When::LosesLife(_) => 6,
            When::Draws(..) => 7,
            When::Discards(_) | When::DiscardsSome(_) | When::IsDiscarded => 8,
            When::Targeted => 9,
            When::Step(Step::Upkeep, _) => 10,
            When::Step(Step::Draw, _) => 11,
            When::Step(Step::BeginningOfCombat, _) => 12,
            When::Step(Step::PrecombatMain, _) => 26,
            When::Step(Step::PostcombatMain, _) => 28,
            When::Step(..) => 13,
            When::HitsPlayer(..) => 14,
            When::DealsCombatDamage(_) => 15,
            When::Taps(_) => 16,
            When::Untaps(_) => 17,
            When::Sacrificed(_) => 18,
            When::Counters(..) => 19,
            When::Scries(_) => 20,
            When::Surveils(_) => 21,
            When::Loyalty(_) => 22,
            When::CombatDamageTo(_) => 23,
            When::Blocks(_) => 24,
            When::IsDealtDamage(_) => 25,
            When::LeavesGraveyard(_) => 27,
        }
    }
}
pub const EVENTS: usize = 29;

#[derive(Clone, Debug)]
pub struct Triggered {
    pub when: When,
    /// Or on this.
    pub or: Option<When>,
    /// Asked only as it triggers.
    pub condition: Option<Cond>,
    /// Its text, or one for each mode.
    pub modes: Box<[u16]>,
    pub modal: bool,
    /// More than one may be chosen: which ones each of `modes` is.
    pub sets: Box<[Box<[u8]>]>,
    pub modes_once: bool,
    pub once_per_turn: bool,
    /// "One or more": once for all there is of it at the same time (603.2c).
    pub some: bool,
    /// No mode has to be chosen.
    pub optional: bool,
    pub from_graveyard: bool,
}

/// What an effect changes about an object (613.1), all but its size changed
/// by so much.
#[derive(Copy, Clone, Debug, PartialEq, Default)]
pub struct Change {
    pub add_types: u8,
    pub set_types: Option<u8>,
    pub add_subtypes: u128,
    pub set_subtypes: Option<u128>,
    pub all_creature_types: bool,
    pub chosen_type: bool,
    pub set_colors: Option<u8>,
    pub set_name: Option<u16>,
    pub lose_abilities: bool,
    pub kw: u32,
    /// The card that has the abilities it gives, if any.
    pub holder: u16,
    pub size: Option<(i32, i32)>,
    /// So much is added to its power and toughness (613.4c).
    pub plus: (i32, i32),
}

impl Change {
    /// Whether it changes types, colours or the name (613.1c-e).
    pub fn of_kind(&self) -> bool {
        self.add_types != 0
            || self.set_types.is_some()
            || self.add_subtypes != 0
            || self.set_subtypes.is_some()
            || self.all_creature_types
            || self.chosen_type
            || self.set_colors.is_some()
            || self.set_name.is_some()
    }

    /// Whether it's about abilities or size too.
    pub fn gives(&self) -> bool {
        self.kw != 0
            || self.holder != 0
            || self.lose_abilities
            || self.size.is_some()
            || self.plus != (0, 0)
    }
}

impl Static {
    /// Of `does`.
    pub(crate) fn does(&self, changes: &[Change], cards: &[Card]) -> u16 {
        let change = self.change.map(|n| &changes[n as usize]);
        let any = |f: fn(&Change) -> bool| change.is_some_and(f);
        let sizes = (self.power, self.toughness) != (Num::Fixed(0), Num::Fixed(0));
        let given = |kind| change.is_some_and(|c| cards[c.holder as usize].has_any(kind));
        [
            (does::KIND, any(Change::of_kind)),
            (does::GIVES, any(Change::gives)),
            (does::LOSES, any(|c| c.lose_abilities)),
            (does::KEYWORDS, self.kw != 0),
            (does::RULES, self.rules != 0),
            (does::SIZE, sizes),
            (does::MANA, given(does::MANA)),
            (does::ACTIVATED, given(does::ACTIVATED)),
            (does::TRIGGERED, given(does::TRIGGERED)),
        ]
        .into_iter()
        .filter(|x| x.1)
        .fold(0, |all, x| all | x.0)
    }
}

/// A static ability that changes what objects are.
#[derive(Clone, Copy, Debug)]
pub struct Static {
    pub filter: F,
    pub condition: Option<Cond>,
    pub power: Num,
    pub toughness: Num,
    pub change: Option<u16>,
    pub kw: u32,
    /// What it says about them that isn't an ability of theirs.
    pub rules: u32,
}

/// What the static abilities of a card may do to an object.
pub mod does {
    /// Change its types, colours or name.
    pub const KIND: u16 = 1;
    /// Change its abilities or size, by a `Change`.
    pub const GIVES: u16 = 2;
    /// Take its abilities away.
    pub const LOSES: u16 = 4;
    pub const KEYWORDS: u16 = 8;
    pub const RULES: u16 = 16;
    /// Add to its power or toughness.
    pub const SIZE: u16 = 32;
    /// Give it abilities of these kinds.
    pub const MANA: u16 = 64;
    pub const ACTIVATED: u16 = 128;
    pub const TRIGGERED: u16 = 256;
}

/// Any other static ability.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mod {
    EntersTapped(F),
    EntersWith(F, Counter, Num),
    DoubleTokens,
    /// Tokens with one of these types are this card instead.
    TokensInstead(u8, u16),
    /// Those on these, or only those that an effect puts there (614.16).
    DoubleCounters {
        on: F,
        by_effect: bool,
    },
    DoubleDamage {
        by: F,
        to_opponents: bool,
    },
    MoreDamage {
        by: F,
        to_opponents: bool,
        /// Whether it's combat damage, if that matters.
        combat: Option<bool>,
        n: i32,
    },
    MoreCounters(F, Counter, i32),
    MoreLife(i32),
    NoLifeGain,
    ExileInstead(F),
    CostsLess(F, u8),
    CostsLessBy(F, Num),
    /// Such spells of its controller's have the triggered ability of this
    /// card, which looks for them being cast.
    CastTrigger(F, u16),
    /// Such spells of its controller's may be cast with a creature like this
    /// sacrificed, and trigger this then (702.153).
    Casualty(F, F, u16),
    /// Such cards of its controller's trigger the ability of this card when
    /// they're the first drawn in a turn (702.94).
    Miracle(F, u16),
    CostsMore(F, u8),
    AnyMana(F, Option<Cond>),
    Uncounterable(F),
    CantLose,
    /// Cards that may be played from where they are; "free": without paying.
    MayPlay {
        what: F,
        condition: Option<Cond>,
        cast_only: bool,
        free: bool,
        once_per_type: bool,
        once: bool,
    },
    Flash,
    AnotherLand,
    NoMaxHand,
    PlayerHexproof,
    /// Nobody can cast spells, or activate abilities but for mana.
    NoCasting(Option<Cond>),
    NoActivating(Option<Cond>),
    /// These have split second (702.61).
    SplitSecond(F),
    /// These entering doesn't cause abilities to trigger.
    EntersQuietly(F),
    /// It controls what it's attached to for its controller.
    ControlsHost,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum AsEnters {
    Color,
    CreatureType,
    CardName,
    LandName,
    /// Whether they behold one of these; if they don't, it enters tapped.
    Behold(F),
}

/// How else than for its mana cost a card may be cast.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Extra {
    /// So much less for each, or if the condition holds.
    LessPer(u8, F),
    LessIf(u8, Cond),
    LessBy(Num),
    /// So many times this.
    LessMana(Cost, Num),
}

#[derive(Clone, Debug, Default)]
pub struct Card {
    pub name: String,
    /// The same for cards with the same name.
    pub name_id: u16,
    pub types: u8,
    pub supers: u8,
    pub colors: u8,
    pub subtypes: u128,
    pub token: bool,
    pub power: i32,
    pub toughness: i32,
    /// Characteristic-defining, in every zone (604.3).
    pub sized: Option<(Num, Num)>,
    /// It adds to the toughness of those that are tapped, or attack, or don't.
    pub for_a_moment: bool,
    pub loyalty: u8,
    pub kw: u32,
    pub rules: u32,
    pub cost: Cost,
    pub mana: Box<[ManaAbility]>,
    pub enters_tapped: bool,
    /// It does if this holds.
    pub enters_tapped_if: Option<Cond>,
    /// It can be cast only if this holds.
    pub cast_only_if: Option<Cond>,
    pub enters_with: Box<[(Counter, Num, Option<Cond>)]>,
    pub as_enters: Option<AsEnters>,
    /// What an ability of its chooses later.
    pub chooses: Option<AsEnters>,
    pub unblockable_by: Option<F>,
    /// Hexproof from these colours, and from these types.
    pub hexproof_from: (u8, u8),
    /// The modes of the spell, one if it isn't modal.
    pub modes: Box<[u16]>,
    pub modal: bool,
    /// As in `Triggered`.
    pub sets: Box<[Box<[u8]>]>,
    pub enchants: Option<F>,
    pub kicker: Option<Cost>,
    pub flashback: Option<Cost>,
    /// Its number among the cards with paradigm, from 1.
    pub paradigm: u8,
    /// It asks which colours of mana were spent on it, or on other spells
    /// that are cast.
    pub asks_hues: (bool, bool),
    /// What it takes beside mana.
    pub flashback_price: Option<Price>,
    /// With a condition.
    pub alternative: Option<(Cost, Cond)>,
    pub alternative_price: Option<Box<Price>>,
    /// What each of `modes` costs more, or less if they're `Modes::Life`.
    pub mode_prices: Box<[Price]>,
    pub mode_kind: Modes,
    /// Paid too, to cast it any time.
    pub flash_for: Option<Cost>,
    pub additional: Option<Price>,
    /// Or this much mana, rather than the sacrifice.
    pub or_pay: Option<Cost>,
    pub from_graveyard_for: Option<Price>,
    pub less: Box<[Extra]>,
    pub convoke: bool,
    /// Has an ability that triggers as it's cast itself.
    pub cast_trigger: bool,
    pub activated: Box<[Activated]>,
    pub triggered: Box<[Triggered]>,
    pub statics: Box<[Static]>,
    /// What those do together, of `does`.
    pub does: u16,
    pub mods: Box<[Mod]>,
    /// Its abilities ask what it dealt damage to this turn.
    pub remembers_damage: bool,
    pub begins_on_battlefield: bool,
    /// The spell a copy of which its controller may cast from exile while
    /// it's prepared (723.3c).
    pub prepares: Option<u16>,
    /// It's such a spell.
    pub prepare_spell: bool,
    pub enters_prepared: bool,
    /// An effect that has abilities, like an emblem: until its controller's
    /// next turn, or for the rest of the game.
    pub fades: bool,
    pub effect: bool,
}

impl Cost {
    /// How many symbols there are of `mono`.
    pub fn twos(&self) -> u8 {
        self.mono.count_ones() as u8 + self.monos
    }
}

impl Card {
    /// Whether it has abilities of this kind: `does::MANA`, `ACTIVATED` or
    /// `TRIGGERED`.
    #[inline]
    pub fn has_any(&self, kind: u16) -> bool {
        match kind {
            does::MANA => !self.mana.is_empty(),
            does::ACTIVATED => !self.activated.is_empty(),
            _ => !self.triggered.is_empty(),
        }
    }
    pub fn is(&self, types: u8) -> bool {
        self.types & types != 0
    }
    /// Whether it can be cast any time its caster has priority (304.1,
    /// 702.8a).
    pub fn instant_speed(&self) -> bool {
        self.is(ty::INSTANT) || self.kw & kw::Flash != 0
    }
    /// Whether its owner may do something with it in their hand outside a main
    /// phase.
    pub fn quick_in_hand(&self) -> bool {
        self.instant_speed()
            || self.flash_for.is_some()
            || self.activated.iter().any(|a| a.from_hand)
    }
    /// Whether the size it has or gives depends on something else in the
    /// game.
    pub fn varies(&self) -> bool {
        let fixed = |n: Num| matches!(n, Num::Fixed(_));
        self.sized.is_some()
            || self.for_a_moment
            || self.statics.iter().any(|x| {
                let sizes = (x.power, x.toughness) != (Num::Fixed(0), Num::Fixed(0));
                sizes && (x.condition.is_some() || !fixed(x.power) || !fixed(x.toughness))
            })
    }
    /// Whether it may do something in a graveyard.
    pub fn works_in_graveyard(&self) -> bool {
        self.flashback.is_some()
            || self.from_graveyard_for.is_some()
            || self.activated.iter().any(|a| a.from_graveyard)
            || self.triggered.iter().any(|t| t.from_graveyard)
    }
}

pub struct Table {
    pub cards: Vec<Card>,
    pub texts: Vec<Text>,
    /// That of a permanent spell where no card has any.
    pub(crate) blank: Text,
    pub filters: Vec<Filter>,
    pub nums: Vec<Num>,
    pub conds: Vec<Cond>,
    pub changes: Vec<Change>,
    pub prices: Vec<Price>,
    pub entries: Vec<Entry>,
    pub subtype_names: Vec<String>,
    /// The subtypes that go with each card type, by its bit.
    pub subtypes_of: [u128; 8],
    /// Those a basic land type is (205.3i).
    pub(crate) basic_types: u128,
    /// Those that let an artifact be attached to something (301.5, 301.6).
    pub(crate) equipment: u128,
    /// The kind of counter that is a hone counter, if any card has them.
    pub(crate) hone: Option<u8>,
    /// How many of `changes` make something lose its abilities.
    pub(crate) losers: usize,
    pub(crate) by_id: HashMap<String, u16>,
    pub(crate) names: HashMap<String, u16>,
    pub(crate) counters: Vec<String>,
    /// While compiling: what the last named instruction is called.
    pub(crate) called: String,
    /// The instruction that dealt damage, and how many so named the text has.
    pub(crate) damage_called: String,
    pub(crate) damages: u8,
    /// While compiling: the name of the card being added.
    pub(crate) adding: String,
    /// While compiling: a creature type is chosen.
    pub(crate) chooses_type: bool,
    /// While compiling: the text counts its resolutions.
    pub(crate) counting: bool,
    /// While compiling: a copy keeps its targets.
    pub(crate) same_targets: bool,
    /// Some card asks what mana was spent on a spell.
    pub asks_paid: bool,
    /// Some are Roles.
    pub(crate) roles: bool,
    /// The change of a base size to one that isn't known before.
    pub sizes: u16,
    /// How many cards with paradigm there are.
    pub(crate) paradigms: u8,
}

impl Default for Table {
    fn default() -> Self {
        Table {
            // Number 0 of these means none.
            cards: vec![Card::default()],
            changes: vec![Change::default()],
            texts: vec![],
            blank: Text::default(),
            filters: vec![],
            nums: vec![],
            conds: vec![],
            prices: vec![],
            entries: vec![],
            subtype_names: vec![],
            subtypes_of: [0; 8],
            basic_types: 0,
            equipment: 0,
            hone: None,
            losers: 0,
            by_id: HashMap::new(),
            names: HashMap::new(),
            counters: vec!["finality".into(), "MinusOneMinusOne".into()],
            called: String::new(),
            damage_called: String::new(),
            adding: String::new(),
            damages: 0,
            chooses_type: false,
            counting: false,
            same_targets: false,
            asks_paid: false,
            roles: false,
            sizes: 0,
            paradigms: 0,
        }
    }
}

impl Table {
    pub fn creature_types(&self) -> u128 {
        self.subtypes_of[0]
    }
    /// The oracle ids of the cards and tokens that have one, with their places.
    pub fn ids(&self) -> impl Iterator<Item = (&str, u16)> {
        let alone = |id: &'_ String| id.find(' ').unwrap_or(id.len());
        (self.by_id.iter()).map(move |(id, i)| (&id[..alone(id)], *i))
    }
    /// Whether `f` is about what a spell targets.
    pub(crate) fn aims(&self, f: F) -> bool {
        let x = &self.filters[f as usize];
        x.targets.is_some()
            || x.targets_player.is_some()
            || (0..x.any_of.1 as u16).any(|k| self.aims(x.any_of.0 + k))
    }
    pub fn counter_name(&self, kind: u8) -> &str {
        self.counters.get(kind as usize).map_or("", |c| c)
    }
    pub fn name_id(&self, name: &str) -> u16 {
        self.names.get(name).copied().unwrap_or(u16::MAX)
    }
    pub fn name_of(&self, id: u16) -> &str {
        let found = self.names.iter().find(|x| *x.1 == id);
        found.map_or("", |x| x.0)
    }
}
