//! The game state: fixed-size and `Copy`, so a game is copied with a
//! `memcpy` and played on in place.
use crate::cards::{Card, EVENTS, End, F, Log, Op, Table, ty};

/// Two forty-card decks, and the tokens, copies of spells and emblems there
/// are at once.
pub const OBJECTS: usize = 128;
pub const NONE: u8 = 255;
/// In `Object::attacking`: the defending player, not a planeswalker.
pub const PLAYER: u8 = 254;
/// In `Object::attacking`: the planeswalker it attacked is gone (506.4c).
pub const GONE: u8 = 253;
/// In `Object::chosen`.
pub const UNCHOSEN: u16 = u16::MAX;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Zone {
    /// No object: a slot for a token, a copy of a spell or an emblem.
    Nowhere,
    /// Made, and about to be put where it goes.
    Made,
    Library,
    Hand,
    Battlefield,
    Graveyard,
    Exile,
    Stack,
    Command,
}

#[derive(Copy, Clone, Debug)]
pub struct Object {
    pub card: u16,
    /// Changed as it changes zones: then it's a new object (400.7).
    pub generation: u8,
    pub zone: Zone,
    pub owner: u8,
    pub controller: u8,
    /// Who controls it but for control-changing effects.
    pub under: u8,
    /// A token, a copy of a spell or an emblem: no card.
    pub token: bool,
    pub tapped: bool,
    pub sick: bool,
    /// What it attacks: `PLAYER`, a planeswalker or, not attacking, `NONE`.
    pub attacking: u8,
    pub blocked: bool,
    /// The attacker it blocks; itself once that one is gone (it stays a
    /// blocking creature, 509.1g). `NONE` if it isn't blocking.
    pub blocking: u8,
    pub deathtouched: bool,
    /// Activated a loyalty ability this turn (606.3).
    pub spoke: bool,
    /// Since it entered.
    pub dealt_combat_damage: bool,
    /// Declared an attacker this turn.
    pub attacked: bool,
    pub kicked: bool,
    /// It was cast, and from a hand.
    pub cast: bool,
    pub from_hand: bool,
    pub from_graveyard: bool,
    pub x: u8,
    pub stun: u8,
    /// Counters of one other kind, and how many.
    pub own: (u8, u16),
    pub loyalty: u16,
    pub damage: i32,
    /// +1/+1 counters.
    pub counters: i32,
    /// Until end of turn.
    pub power: i32,
    pub toughness: i32,
    pub rules: u32,
    /// What it's attached to; of the copy of a prepare spell in exile, the
    /// permanent that is prepared.
    pub host: u8,
    /// The copy in exile of its prepare spell, if it's prepared.
    pub prepared: u8,
    /// When it entered, or was attached (613.7).
    pub stamp: u16,
    /// The colour, subtype or name chosen as it entered.
    pub chosen: u16,
    /// Its abilities, by number: activated this turn, activated ever,
    /// triggered this turn; and the modes chosen for it.
    pub used: u8,
    pub ever: u8,
    pub fired: u8,
    pub modes: u8,
    /// The types of the cards played this turn because it says they may be.
    pub played: u8,
    pub resolved: u8,
    /// It has haste this turn, for the mana spent on it.
    pub hasty: bool,
    /// The turn it came to where it is.
    pub since: u16,
    /// Changes that are part of what a copy is (707.9).
    pub except: [u16; 2],
    /// What it enters as (`Object::entered_as`).
    pub enters_as: u16,
    /// What it exiled; of a card in exile, the permanent it's there until it
    /// leaves (610.3).
    pub held: Tgt,
    /// Who may play it from exile or a graveyard, and through which turn.
    pub may_play: u8,
    pub through: u16,
    pub cast_only: bool,
    pub flashback: bool,
    /// The object this card last was, as it left the battlefield (608.2h).
    pub was: Was,
}

/// What it took to cast a spell: how much mana, of which colours, and {X}.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Paid {
    pub mana: u8,
    pub hues: u8,
    pub x: u8,
    /// How many spells were cast before it that turn.
    pub nth: u8,
}

/// What something is, but for its abilities and size (613.1a-e).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Looks {
    pub subtypes: u128,
    pub name: u16,
    pub types: u8,
    pub supers: u8,
    pub colors: u8,
}

/// What effects may still ask of a permanent that has left.
#[derive(Copy, Clone, Debug)]
pub struct Was {
    /// Where it was.
    pub zone: Zone,
    pub looks: Looks,
    pub power: i32,
    pub toughness: i32,
    pub counters: i32,
    pub kw: u32,
    pub own: (u8, u16),
    pub generation: u8,
    pub controller: u8,
    /// What was true of it by itself, of `cards::is`.
    pub is: u32,
    pub stun: u8,
    pub mana_value: u8,
    pub resolved: u8,
    pub chosen: u16,
    pub came: Came,
    /// What it was attached to.
    pub host: Tgt,
}

/// How a permanent was cast, if it was.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Came {
    pub kicked: bool,
    pub cast: bool,
    pub from_hand: bool,
    pub from_graveyard: bool,
}

impl Object {
    pub fn came(&self) -> Came {
        Came {
            kicked: self.kicked,
            cast: self.cast,
            from_hand: self.from_hand,
            from_graveyard: self.from_graveyard,
        }
    }
}

const EMPTY: Object = Object {
    card: 0,
    generation: 0,
    zone: Zone::Nowhere,
    owner: 0,
    controller: 0,
    under: 0,
    token: false,
    tapped: false,
    sick: false,
    attacking: NONE,
    blocked: false,
    blocking: NONE,
    deathtouched: false,
    spoke: false,
    dealt_combat_damage: false,
    attacked: false,
    kicked: false,
    cast: false,
    from_hand: false,
    from_graveyard: false,
    x: 0,
    stun: 0,
    own: (0, 0),
    loyalty: 0,
    damage: 0,
    counters: 0,
    power: 0,
    toughness: 0,
    rules: 0,
    host: NONE,
    prepared: NONE,
    stamp: 0,
    chosen: UNCHOSEN,
    used: 0,
    ever: 0,
    fired: 0,
    modes: 0,
    played: 0,
    resolved: 0,
    hasty: false,
    since: 0,
    except: [0; 2],
    enters_as: 0,
    held: Tgt::None,
    may_play: NONE,
    through: 0,
    cast_only: false,
    flashback: false,
    was: Was {
        zone: Zone::Nowhere,
        looks: Looks {
            subtypes: 0,
            name: 0,
            types: 0,
            supers: 0,
            colors: 0,
        },
        power: 0,
        toughness: 0,
        counters: 0,
        kw: 0,
        own: (0, 0),
        generation: 0,
        controller: 0,
        is: 0,
        stun: 0,
        mana_value: 0,
        resolved: 0,
        chosen: UNCHOSEN,
        came: Came {
            kicked: false,
            cast: false,
            from_hand: false,
            from_graveyard: false,
        },
        host: Tgt::None,
    },
};

/// Objects in order.
#[derive(Copy, Clone, Debug)]
pub struct List<const N: usize> {
    len: u8,
    at: [u8; N],
}

impl<const N: usize> Default for List<N> {
    fn default() -> Self {
        List { len: 0, at: [0; N] }
    }
}

impl<const N: usize> std::ops::Deref for List<N> {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.at[..self.len as usize]
    }
}

impl<const N: usize> std::ops::DerefMut for List<N> {
    fn deref_mut(&mut self) -> &mut [u8] {
        &mut self.at[..self.len as usize]
    }
}

impl<const N: usize> List<N> {
    pub fn push(&mut self, x: u8) {
        self.at[self.len as usize] = x;
        self.len += 1;
    }
    pub fn pop(&mut self) -> Option<u8> {
        self.len = self.len.checked_sub(1)?;
        Some(self.at[self.len as usize])
    }
    pub fn insert_first(&mut self, x: u8) {
        self.at.copy_within(0..self.len as usize, 1);
        self.at[0] = x;
        self.len += 1;
    }
    pub fn remove(&mut self, x: u8) {
        if let Some(i) = self.iter().position(|y| *y == x) {
            self.at.copy_within(i + 1..self.len as usize, i);
            self.len -= 1;
        }
    }
    pub fn clear(&mut self) {
        self.len = 0;
    }
}

pub type All = List<OBJECTS>;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Tgt {
    None,
    Player(u8),
    /// A slot, and its generation as it was chosen.
    Object(u8, u8),
    /// An ability on the stack, by its number.
    Ability(u16),
}

/// What a spell or ability on the stack is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Spell,
    Activated,
    Triggered,
}

/// How a spell is cast (601.2b, 601.3).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Way {
    /// For its mana cost.
    Cost,
    Flashback,
    Alternative,
    /// With a cost added for flash.
    Flash,
    Free,
    /// From a graveyard, with costs added.
    Graveyard,
    /// With the flashback that something gave it beside its own, for its mana
    /// cost.
    GivenFlashback,
}

pub const TARGETS: usize = 8;

#[derive(Copy, Clone, Debug)]
pub struct Item {
    pub kind: Kind,
    pub way: Way,
    /// The card whose text it follows, that text, and the object it came
    /// from.
    pub card: u16,
    pub text: u16,
    pub source: u8,
    pub generation: u8,
    pub controller: u8,
    pub x: u8,
    pub kicked: bool,
    /// It was cast from a graveyard for its flashback cost: exiled after.
    pub flashback: bool,
    /// How many targets were chosen, `Tgt::None` counted.
    pub chosen: u8,
    pub targets: [Tgt; TARGETS],
    /// What the ability triggered on, whom that was about, and how much.
    pub triggering: Tgt,
    pub about: u8,
    pub amount: i32,
    /// It triggered as something left the battlefield, and finds that where
    /// it went (400.7).
    pub looks_back: bool,
    /// The ability's number among its source's triggered ones.
    pub number: u8,
    /// Which one it is on the stack.
    pub id: u16,
    /// What was sacrificed to pay for it.
    pub paid: Tgt,
    /// The object that gave the source the ability.
    pub granter: u8,
    /// What the source exiled.
    pub held: Tgt,
}

pub const NO_ITEM: Item = Item {
    kind: Kind::Spell,
    way: Way::Cost,
    card: 0,
    text: 0,
    source: NONE,
    generation: 0,
    controller: 0,
    x: 0,
    kicked: false,
    flashback: false,
    chosen: 0,
    targets: [Tgt::None; TARGETS],
    triggering: Tgt::None,
    about: NONE,
    amount: 0,
    looks_back: false,
    number: 0,
    id: 0,
    paid: Tgt::None,
    granter: NONE,
    held: Tgt::None,
};

impl Object {
    /// The change it entered with: it isn't that before, wherever it's put onto the
    /// battlefield from.
    pub(crate) fn entered_as(&self) -> u16 {
        match self.zone {
            Zone::Battlefield => self.enters_as,
            _ => 0,
        }
    }
}

impl Item {
    pub fn chosen(&self) -> &[Tgt] {
        &self.targets[..self.chosen as usize]
    }
    /// The same with `t` chosen as target `n`, the last one so far.
    pub(crate) fn aimed_at(&self, n: u8, t: Tgt) -> Item {
        let mut item = *self;
        item.targets[n as usize] = t;
        item.chosen = n + 1;
        item
    }
}

/// A stack or queue of spells and abilities.
#[derive(Copy, Clone, Debug)]
pub struct Items<const N: usize> {
    pub len: u8,
    pub at: [Item; N],
}

impl<const N: usize> Items<N> {
    pub fn new() -> Self {
        Items {
            len: 0,
            at: [NO_ITEM; N],
        }
    }
    /// `false` if there's no room.
    #[must_use]
    pub fn push(&mut self, x: Item) -> bool {
        if self.len as usize == N {
            return false;
        }
        self.at[self.len as usize] = x;
        self.len += 1;
        true
    }
    pub fn pop(&mut self) -> Option<Item> {
        self.len = self.len.checked_sub(1)?;
        Some(self.at[self.len as usize])
    }
    pub fn remove(&mut self, i: usize) -> Item {
        let x = self.at[i];
        self.at.copy_within(i + 1..self.len as usize, i);
        self.len -= 1;
        x
    }
}

impl<const N: usize> Default for Items<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> std::ops::DerefMut for Items<N> {
    fn deref_mut(&mut self) -> &mut [Item] {
        &mut self.at[..self.len as usize]
    }
}

impl<const N: usize> std::ops::Deref for Items<N> {
    type Target = [Item];
    fn deref(&self) -> &[Item] {
        &self.at[..self.len as usize]
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Step {
    Untap,
    Upkeep,
    Draw,
    PrecombatMain,
    BeginningOfCombat,
    DeclareAttackers,
    DeclareBlockers,
    FirstStrikeDamage,
    CombatDamage,
    EndOfCombat,
    PostcombatMain,
    End,
    Cleanup,
}

/// What the game waits for.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Pending {
    /// `State::player` has priority.
    Priority,
    /// Of `State::casting`: kicker, X (up to this much), the mode, whether to
    /// sacrifice rather than pay more, target `n`.
    Kick,
    X(u8),
    Mode,
    SacrificeOrPay,
    Target(u8),
    /// Of the first waiting trigger.
    TriggerMode,
    TriggerTarget(u8),
    /// Objects, one at a time (`State::pick`).
    Pick,
    /// Whether this creature attacks; the next one is after it on the
    /// battlefield.
    Attack(u8),
    /// What this creature blocks.
    Block(u8),
    /// Whether this attacker assigns lethal damage to the `n`-th creature
    /// blocking it.
    Damage(u8, u8),
    /// Whether the `n`-th card from the top stays there; this many are left.
    Scry(u8, u8),
    Surveil(u8, u8),
    /// "You may".
    May,
    /// Which of so many ways to go on.
    Branch(u8),
    /// Whether to pay, and how much for {X}.
    Pay,
    /// The colour, subtype or name this chooses as it enters.
    EnterChoice(u8),
    /// What this Aura, not cast, enters attached to.
    Enchant(u8),
    /// A new target `n` for the spell or ability at this place on the stack.
    Retarget(u8, u8),
    /// Whether this card begins the game on the battlefield (103.6a).
    Begin(u8),
    /// Which of the exiled cards to cast without paying.
    CastFree,
    /// Whether the card goes on top of its owner's library.
    Top(u8),
    /// Which of the two piles goes to the hand: the face-down one, for yes.
    Pile,
    Over,
}

/// What the objects picked are for.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum For {
    /// The hand size (514.1).
    Cleanup,
    /// The legend rule: which one stays.
    Legend,
    /// Costs of `State::casting`.
    SacrificeCost,
    ExileCost,
    DiscardCost,
    TapCost,
    CrewCost,
    CounterCost,
    /// The payment an instruction offers.
    Payment,
    Op(Op),
}

#[derive(Copy, Clone, Debug)]
pub struct Pick {
    /// Which may be picked, by slot.
    pub from: u128,
    pub min: u8,
    pub max: u8,
    pub taken: List<96>,
    pub why: For,
}

/// An effect that lasts (611.2): what it applies to, by slot, and the change
/// it makes; or, without one, who controls them.
#[derive(Copy, Clone, Debug, Default)]
pub struct Lasting {
    pub on: u128,
    pub change: u16,
    pub controller: u8,
    pub until: End,
    pub stamp: u16,
    /// The power and toughness, if the change is `Table::sizes`.
    pub size: (i16, i16),
}

/// What an instruction did, for the ones after it that speak of it.
#[derive(Copy, Clone, Debug, Default)]
pub struct Named {
    pub objects: u128,
    pub n: i32,
    pub excess: i32,
    /// The players who sacrificed something, a bit each.
    pub players: u8,
    /// The objects were chosen, not moved.
    pub chosen: bool,
    /// It was put on top of a library, or it's the only card there.
    pub on_top: bool,
}

/// What a player did this turn.
#[derive(Copy, Clone, Debug, Default)]
pub struct Turn {
    pub attacked: bool,
    pub gained: i32,
    pub gains: u8,
    pub lost: i32,
    pub draws: u8,
    /// Instant and sorcery spells cast, all, and the noncreature ones.
    pub spells: u8,
    pub cast: u8,
    pub noncreature: u8,
    pub scries: u8,
    pub surveils: u8,
    pub milled: u8,
    pub discards: u8,
    pub loyalty: u8,
    /// The colours of the spells cast.
    pub hues: u8,
    /// Cards that left their graveyard, creatures they controlled that died,
    /// and cards of theirs that were exiled.
    pub left: u8,
    pub deaths: u8,
    pub exiled: u8,
    pub burned: i32,
}

impl Turn {
    pub fn of(&self, what: Log) -> i32 {
        match what {
            Log::Attacked => self.attacked as i32,
            Log::LifeGained => self.gained,
            Log::LifeLost => self.lost,
            Log::Scried => self.scries as i32,
            Log::Surveilled => self.surveils as i32,
            Log::Drew => self.draws as i32,
            Log::Milled => self.milled as i32,
            Log::Discarded => self.discards as i32,
            Log::Cast => self.cast as i32,
            Log::CastNoncreature => self.noncreature as i32,
            Log::Loyalty => self.loyalty as i32,
            Log::Burned => self.burned,
            Log::CastSpells => self.spells as i32,
            // Whether there was one.
            Log::CastColored(c) => (self.hues & c != 0) as i32,
            Log::LeftGraveyard => self.left as i32,
            Log::Lost => self.deaths as i32,
            Log::Exiled => self.exiled as i32,
            // No one player's (`State::died`).
            Log::Died => 0,
        }
    }
}

/// Combat damage a creature assigns: source, recipient (`PLAYER`: what it
/// attacks), amount.
pub type Assigned = (u8, u8, i32);

pub const LASTING: usize = 64;

#[derive(Copy, Clone, Debug)]
pub struct State {
    pub objects: [Object; OBJECTS],
    /// Of each that is a spell, or the permanent it became; and of what that
    /// was last.
    pub paid: [Paid; OBJECTS],
    /// Those a player put counters on this turn, for each player.
    pub grew: [u128; 2],
    /// Those that may be played (`Object::may_play`) with mana of any type,
    /// and that are exiled instead of being put into a graveyard after.
    pub any_mana: u128,
    pub exiled_after: u128,
    pub battlefield: All,
    pub hand: [List<96>; 2],
    /// The top is last.
    pub library: [List<96>; 2],
    pub graveyard: [List<96>; 2],
    pub exile: All,
    /// Emblems.
    pub command: List<16>,
    pub life: [i32; 2],
    pub poison: [u8; 2],
    /// Unspent mana, and the part of it that lasts until end of turn.
    pub pool: [[u8; 6]; 2],
    pub lasting_pool: [[u8; 6]; 2],
    /// Unspent mana only for such spells.
    pub kept: [(F, [u8; 6]); 2],
    /// What each player's sources of a kind make besides when they're tapped
    /// for mana this turn.
    pub more: [(F, [u8; 6]); 2],
    /// Drew from an empty library since state-based actions were checked.
    pub drew_from_empty: [bool; 2],
    pub stack: Items<48>,
    pub triggers: Items<48>,
    /// What happens at the beginning of the next end step.
    pub delayed: Items<8>,
    /// What happens at the beginning of their controllers' next main phase.
    pub mains: Items<2>,
    /// The spell or ability being cast or activated.
    pub casting: Item,
    /// What it's to be paid with, as chosen so far.
    pub paying: u128,
    /// The one resolving, the instruction it's at, and what it has done.
    pub resolving: Option<(Item, u16)>,
    pub named: Named,
    pub that: u8,
    /// How far the instruction it's at has come: whom it has asked, a bit
    /// each, what they chose, by slot, and what was answered last.
    pub stage: u8,
    pub asked: u8,
    pub chosen: u128,
    pub answer: u16,
    /// Whether what is done now is what `next` is about: `named` once it's
    /// done.
    pub naming: bool,
    pub next: Named,
    /// The players who said they'd do it, a bit each.
    pub agreed: u8,
    /// The cards an instruction looks at.
    pub looked: u128,
    /// What the spell or ability resolving moved to another zone, and how many
    /// permanents it exiled.
    pub moved: u128,
    pub exiled: u8,
    /// The players who drew a card as it resolves, a bit each.
    pub drew: u8,
    /// The abilities that trigger once on all there is at the same time and
    /// have: whose, by its source, and their numbers.
    pub had: [(u8, u8); 8],
    pub had_len: u8,
    /// How far the casting has come, and whether its additional cost is a
    /// sacrifice rather than mana.
    pub casting_stage: u8,
    pub sacrifices: bool,
    /// What is sacrificed for casualty.
    pub casualty: u8,
    pub pick: Pick,
    /// On their way onto the battlefield.
    pub entering: All,
    /// Those of them that were exiled until something left (610.3c).
    pub back: u128,
    pub lasting: [Lasting; LASTING],
    pub lasting_len: u8,
    pub step: Step,
    pub turn: u16,
    pub active: u8,
    /// Who the game waits for.
    pub player: u8,
    /// Who receives priority once the waiting triggers are on the stack.
    pub receives: u8,
    pub passes: u8,
    pub lands_played: u8,
    /// This turn: how many more each player may play, whose loyalty
    /// abilities they may activate any time, and whether their next spell
    /// can't be countered.
    pub more_lands: [u8; 2],
    pub talks: [Option<F>; 2],
    pub sure: [bool; 2],
    pub more_combats: u8,
    /// Something was declared as an attacker this combat (508.8).
    pub had_attackers: bool,
    pub log: [Turn; 2],
    /// Last turn's.
    pub before: [Turn; 2],
    pub died: u8,
    /// Players, a bit each: whose creatures must be blocked this turn, and
    /// who has no maximum hand size for the rest of the game.
    pub must_block: u8,
    pub no_max_hand: u8,
    /// How many of their next turns each player skips.
    pub skips: [u8; 2],
    /// The players whose lands are tapped for a cost with an eye to what else
    /// they could cast with those left, a bit each.
    pub careful: u8,
    /// This turn, damage can't be prevented.
    pub unpreventable: bool,
    /// The cards with paradigm each player has resolved, a bit each by
    /// `Card::paradigm`.
    pub paradigms: [u32; 2],
    /// Whom the "legend rule" doesn't apply to this turn.
    pub no_legends: u8,
    /// What happens when their controller next casts an instant or sorcery.
    pub watching: Items<4>,
    /// The permanents that are copies of something until end of turn, and
    /// what each is otherwise.
    pub became: [(u8, u16, [u16; 2]); 4],
    /// The last spell that was countered.
    pub countered: Item,
    /// Some effect said who controls something.
    pub swayed: bool,
    pub pending: Pending,
    /// Who won; `NONE` for a draw or a game that goes on.
    pub winner: u8,
    /// State-based actions may apply (704.3).
    pub dirty: bool,
    /// How many permanents make a size depend on something that changes
    /// without a sign: state-based actions may always apply then.
    pub varying: u8,
    /// Something had no room: what goes on from here isn't the game.
    pub full: bool,
    /// Two effects that change how much of something there is have been in an
    /// order that mattered, which nobody was asked for (616.1e).
    pub ordered: bool,
    pub shuffled: [bool; 2],
    /// The cards in hands and libraries that each player has seen and could
    /// say where they are, by slot. Those they're looking at now come once
    /// they've chosen.
    pub known: [u128; 2],
    /// Cards were discarded at random.
    pub at_random: bool,
    pub rng: u64,
    /// The last timestamp, and the last number of an item on the stack.
    pub stamp: u16,
    pub id: u16,
    /// How many abilities there are that trigger on each kind of event.
    pub listeners: [u8; EVENTS],
    /// Permanents and emblems with static abilities of each kind.
    pub statics: All,
    /// What those of `statics` do together, of `cards::does`.
    pub does: u16,
    pub mods: All,
    /// Cards castable any time, and permanents with activated abilities: a
    /// player with neither has nothing to do but in a main phase.
    pub quick: [u8; 2],
    /// Cards in graveyards that do something there.
    pub undead: [u8; 2],
    /// First and double strikers as the first-strike damage step began.
    pub struck: u128,
    pub assigned: [Assigned; 32],
    pub assigned_len: u8,
    /// Damage dealt this turn by sources that ask: source, its generation,
    /// what was dealt it.
    pub dealt: [(u8, u8, Tgt); 24],
    /// What cards were before they last left the battlefield, with their
    /// slots: ones that something on its way asks about. The next goes at
    /// `older_at`.
    pub older: [(u8, Was); 4],
    pub older_at: u8,
    /// The choices since the stack was last empty.
    pub forced: u16,
    pub dealt_len: u8,
}

impl State {
    /// A game about to begin: two libraries, the top card last, seven cards
    /// drawn each, the starting player's first upkeep next.
    pub fn new(table: &Table, decks: [&[u16]; 2], starting: u8) -> State {
        State::with_hands(table, decks, starting, [7; 2])
    }

    /// The same after the players' mulligans (rule 103.5): each keeps the
    /// top cards of their library, so many, and the ones they put on the
    /// bottom are at its bottom already.
    pub fn with_hands(table: &Table, decks: [&[u16]; 2], starting: u8, hands: [usize; 2]) -> State {
        let mut s = State {
            objects: [EMPTY; OBJECTS],
            paid: [Paid::default(); OBJECTS],
            grew: [0; 2],
            any_mana: 0,
            exiled_after: 0,
            battlefield: List::default(),
            hand: [List::default(); 2],
            library: [List::default(); 2],
            graveyard: [List::default(); 2],
            exile: List::default(),
            command: List::default(),
            life: [20; 2],
            poison: [0; 2],
            pool: [[0; 6]; 2],
            lasting_pool: [[0; 6]; 2],
            kept: [(0, [0; 6]); 2],
            more: [(0, [0; 6]); 2],
            drew_from_empty: [false; 2],
            stack: Items::new(),
            triggers: Items::new(),
            delayed: Items::new(),
            mains: Items::new(),
            casting: NO_ITEM,
            paying: 0,
            resolving: None,
            named: Named::default(),
            that: NONE,
            stage: 0,
            asked: 0,
            chosen: 0,
            answer: 0,
            naming: false,
            next: Named::default(),
            agreed: 0,
            looked: 0,
            moved: 0,
            exiled: 0,
            drew: 0,
            had: [(0, 0); 8],
            had_len: 0,
            casting_stage: 0,
            sacrifices: false,
            casualty: NONE,
            pick: Pick {
                from: 0,
                min: 0,
                max: 0,
                taken: List::default(),
                why: For::Cleanup,
            },
            entering: List::default(),
            back: 0,
            lasting: [Lasting::default(); LASTING],
            lasting_len: 0,
            step: Step::Untap,
            turn: 1,
            active: starting,
            player: starting,
            receives: starting,
            passes: 0,
            lands_played: 0,
            more_lands: [0; 2],
            talks: [None; 2],
            sure: [false; 2],
            careful: 0,
            more_combats: 0,
            log: [Turn::default(); 2],
            before: [Turn::default(); 2],
            died: 0,
            must_block: 0,
            no_max_hand: 0,
            skips: [0; 2],
            no_legends: 0,
            had_attackers: false,
            unpreventable: false,
            paradigms: [0; 2],
            watching: Items::new(),
            became: [(NONE, 0, [0; 2]); 4],
            countered: NO_ITEM,
            swayed: false,
            pending: Pending::Priority,
            winner: NONE,
            dirty: false,
            varying: 0,
            full: false,
            ordered: false,
            shuffled: [false; 2],
            known: [0; 2],
            at_random: false,
            rng: 0x9E3779B97F4A7C15,
            stamp: 0,
            id: 0,
            listeners: [0; EVENTS],
            statics: List::default(),
            does: 0,
            mods: List::default(),
            quick: [0; 2],
            undead: [0; 2],
            struck: 0,
            assigned: [(0, 0, 0); 32],
            assigned_len: 0,
            dealt: [(0, 0, Tgt::None); 24],
            older: [(NONE, EMPTY.was); 4],
            older_at: 0,
            forced: 0,
            dealt_len: 0,
        };
        let mut slot = 0;
        for (p, deck) in decks.iter().enumerate() {
            for &card in deck.iter() {
                s.objects[slot as usize] = Object {
                    card,
                    zone: Zone::Library,
                    owner: p as u8,
                    controller: p as u8,
                    under: p as u8,
                    ..EMPTY
                };
                s.library[p].push(slot);
                slot += 1;
            }
        }
        for p in [starting, 1 - starting] {
            for _ in 0..hands[p as usize] {
                let i = *s.library[p as usize].last().unwrap();
                s.put(table, i, Zone::Hand);
            }
        }
        s
    }

    pub fn obj(&self, i: u8) -> &Object {
        &self.objects[i as usize]
    }

    pub fn at(&mut self, i: u8) -> &mut Object {
        &mut self.objects[i as usize]
    }

    pub fn card<'a>(&self, table: &'a Table, i: u8) -> &'a Card {
        &table.cards[self.obj(i).card as usize]
    }

    /// The object `t` names, if it's still the same one.
    pub fn found(&self, t: Tgt) -> Option<u8> {
        match t {
            Tgt::Object(i, g) if self.obj(i).generation == g => Some(i),
            _ => None,
        }
    }

    pub fn target(&self, i: u8) -> Tgt {
        Tgt::Object(i, self.obj(i).generation)
    }

    pub fn below(&mut self, n: usize) -> usize {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (((self.rng >> 32) * n as u64) >> 32) as usize
    }

    /// Rule 701.24a.
    pub fn shuffle(&mut self, p: u8) {
        self.shuffled[p as usize] = true;
        self.lose_track(p);
        for i in (1..self.library[p as usize].len()).rev() {
            let j = self.below(i + 1);
            self.library[p as usize].swap(i, j);
        }
    }

    /// Nobody knows any longer where the cards of this library are.
    pub(crate) fn lose_track(&mut self, p: u8) {
        let library = self.library[p as usize].iter();
        let library = library.fold(0, |all, i| all | 1u128 << i);
        self.known.iter_mut().for_each(|k| *k &= !library);
    }

    /// The cards in hands and libraries that the player who chooses now is
    /// looking at, by slot.
    pub fn looking_at(&self) -> u128 {
        let p = self.player as usize;
        let top = |k: u8| {
            let library = &self.library[p];
            (library.len().checked_sub(1 + k as usize)).map_or(0, |i| 1 << library[i])
        };
        match self.pending {
            Pending::Pick => self.pick.from,
            Pending::Scry(k, _) | Pending::Surveil(k, _) => top(k),
            Pending::Top(i) => 1 << i,
            // Still where they come from.
            Pending::EnterChoice(_) | Pending::Enchant(_) => {
                self.entering.iter().fold(0, |all, i| all | 1 << i)
            }
            // The other pile is face down.
            Pending::Pile => self.looked & !self.chosen,
            _ if self
                .resolving
                .is_some_and(|x| x.0.controller == self.player) =>
            {
                self.looked
            }
            _ => 0,
        }
    }

    /// A slot for something that isn't a card.
    pub fn new_object(&mut self, card: u16, owner: u8) -> Option<u8> {
        // One that an ability on its way may still ask about isn't replaced
        // while there's another.
        let mut asked = 0u128;
        let items = self.stack.iter().chain(self.triggers.iter());
        for x in items.chain(self.resolving.iter().map(|x| &x.0)) {
            asked |= 1 << (x.source & 127);
            if let Tgt::Object(i, _) = x.triggering {
                asked |= 1 << i;
            }
        }
        let free = |i: &u8| self.obj(*i).zone == Zone::Nowhere;
        let mut slots = 0..OBJECTS as u8;
        let Some(i) = (slots.find(|i| asked >> i & 1 == 0 && free(i)))
            .or_else(|| (0..OBJECTS as u8).find(free))
        else {
            self.full = true;
            return None;
        };
        let old = *self.obj(i);
        self.forget(i);
        *self.at(i) = Object {
            card,
            zone: Zone::Made,
            generation: old.generation,
            was: old.was,
            owner,
            controller: owner,
            under: owner,
            token: true,
            ..EMPTY
        };
        Some(i)
    }

    /// Counts the kinds of events that abilities of `card`, or ones it gives
    /// to others, trigger on.
    fn count_card(&mut self, table: &Table, card: &Card, by: i8) {
        for t in &card.triggered {
            for when in [Some(t.when), t.or].into_iter().flatten() {
                let n = &mut self.listeners[when.kind()];
                *n = n.wrapping_add_signed(by);
            }
        }
        for change in card.statics.iter().filter_map(|st| st.change) {
            self.count_change(table, change, by);
        }
    }

    pub fn count_change(&mut self, table: &Table, change: u16, by: i8) {
        let holder = table.changes[change as usize].holder;
        if holder != 0 {
            self.count_card(table, &table.cards[holder as usize], by);
        }
    }

    /// Takes `i` out of the zone it's in.
    fn take(&mut self, table: &Table, i: u8) {
        let o = self.objects[i as usize];
        let (owner, card) = (o.owner as usize, &table.cards[o.card as usize]);
        match o.zone {
            Zone::Library => {
                // The top one, most often.
                if self.library[owner].last() == Some(&i) {
                    self.library[owner].pop();
                } else {
                    self.library[owner].remove(i)
                }
            }
            Zone::Hand => {
                self.hand[owner].remove(i);
                self.quick[owner] -= card.quick_in_hand() as u8;
            }
            Zone::Graveyard => {
                self.graveyard[owner].remove(i);
                if card.works_in_graveyard() || o.may_play != NONE || o.flashback {
                    self.undead[owner] -= 1;
                }
                if card.triggered.iter().any(|t| t.from_graveyard) {
                    self.count_card(table, card, -1);
                }
            }
            Zone::Battlefield => {
                self.battlefield.remove(i);
                self.absent(table, i);
                self.itself_again(i);
                self.unprepare(i);
                self.leave_combat(i);
                for k in 0..self.battlefield.len() {
                    let x = self.battlefield[k];
                    if self.obj(x).host == i {
                        // Rules 704.5m-n.
                        self.at(x).host = NONE;
                        self.dirty = true;
                    }
                }
            }
            Zone::Exile => self.exile.remove(i),
            Zone::Command => {
                self.command.remove(i);
                self.absent(table, i);
            }
            Zone::Nowhere | Zone::Made | Zone::Stack => {}
        }
        for k in 0..self.lasting_len as usize {
            self.lasting[k].on &= !(1 << i);
        }
    }

    /// Rules 723.3a, 723.3c: if it has a prepare spell, a copy of that is made
    /// in exile.
    pub fn prepare(&mut self, table: &Table, i: u8) {
        let o = self.objects[i as usize];
        let Some(spell) = table.cards[o.card as usize].prepares else {
            return;
        };
        if o.zone != Zone::Battlefield || o.prepared != NONE {
            return;
        }
        if let Some(copy) = self.new_object(spell, o.controller) {
            let c = self.at(copy);
            c.zone = Zone::Exile;
            c.host = i;
            self.exile.push(copy);
            self.at(i).prepared = copy;
        }
    }

    /// It's a new object (400.7), of which nothing is known yet.
    fn forget(&mut self, i: u8) {
        self.paid[i as usize] = Paid::default();
        let others = !(1 << i);
        self.grew[0] &= others;
        self.grew[1] &= others;
        self.any_mana &= others;
        self.exiled_after &= others;
    }

    /// Rules 723.3b-c: the copy in exile ceases to exist.
    pub fn unprepare(&mut self, i: u8) {
        let copy = std::mem::replace(&mut self.at(i).prepared, NONE);
        if copy != NONE {
            self.exile.remove(copy);
            let c = self.at(copy);
            c.zone = Zone::Nowhere;
            c.generation = c.generation.wrapping_add(1);
        }
    }

    /// Rule 707.2: it becomes a copy, until end of turn.
    pub fn become_copy(&mut self, table: &Table, i: u8, card: u16, except: [u16; 2]) {
        self.absent(table, i);
        let o = self.objects[i as usize];
        // Only the first time is it itself that it stops being.
        if !self.became.iter().any(|x| x.0 == i) {
            match self.became.iter_mut().find(|x| x.0 == NONE) {
                Some(x) => *x = (i, o.card, o.except),
                None => self.full = true,
            }
        }
        let o = self.at(i);
        (o.card, o.except) = (card, except);
        self.present(table, i);
        self.dirty = true;
    }

    /// It's no copy any more, if it was one for this turn.
    fn itself_again(&mut self, i: u8) {
        if let Some(x) = self.became.iter_mut().find(|x| x.0 == i) {
            let (_, card, except) = std::mem::replace(x, (NONE, 0, [0; 2]));
            let o = self.at(i);
            (o.card, o.except) = (card, except);
        }
    }

    /// The turn ends, and those that became copies are what they were.
    pub fn themselves_again(&mut self, table: &Table) {
        for (i, ..) in self.became {
            if i != NONE {
                self.absent(table, i);
                self.itself_again(i);
                self.present(table, i);
                self.dirty = true;
            }
        }
    }

    /// Its abilities count, as a permanent under its controller.
    pub fn present(&mut self, table: &Table, i: u8) {
        let o = self.objects[i as usize];
        let card = &table.cards[o.card as usize];
        if !card.statics.is_empty() {
            self.statics.push(i);
            self.does |= card.does;
            self.dirty = true;
        }
        if !card.mods.is_empty() {
            self.mods.push(i);
            self.dirty = true;
        }
        self.varying += card.varies() as u8;
        self.quick[o.controller as usize] += !card.activated.is_empty() as u8;
        self.count_card(table, card, 1);
        for x in o.except {
            self.count_change(table, x, 1);
        }
    }

    pub fn absent(&mut self, table: &Table, i: u8) {
        let o = self.objects[i as usize];
        let card = &table.cards[o.card as usize];
        if !card.statics.is_empty() {
            self.statics.remove(i);
            let left = self.statics.iter().map(|&i| self.card(table, i).does);
            self.does = left.fold(0, |all, x| all | x);
            self.dirty = true;
        }
        if !card.mods.is_empty() {
            self.mods.remove(i);
            self.dirty = true;
        }
        self.varying -= card.varies() as u8;
        self.quick[o.controller as usize] -= !card.activated.is_empty() as u8;
        self.count_card(table, card, -1);
        for x in o.except {
            self.count_change(table, x, -1);
        }
    }

    /// Rule 506.4.
    pub fn leave_combat(&mut self, i: u8) {
        let o = self.at(i);
        let attacked = o.attacking != NONE;
        o.attacking = NONE;
        o.blocked = false;
        o.blocking = NONE;
        for k in 0..self.battlefield.len() {
            let b = self.battlefield[k];
            let o = self.at(b);
            if attacked && o.blocking == i {
                o.blocking = b;
            }
            if o.attacking == i {
                o.attacking = GONE;
            }
        }
    }

    /// Moves `i` to another zone, as a new object (400.7); a token that
    /// leaves the battlefield ceases to exist (111.7), and so does a copy of a
    /// spell that leaves the stack (704.5e). A card goes on top of a library.
    pub fn put(&mut self, table: &Table, i: u8, to: Zone) {
        let from = self.objects[i as usize].zone;
        let mut changes = 0u64;
        if from == Zone::Stack && to == Zone::Battlefield {
            // Rule 400.7a: what changes a spell changes what it becomes.
            for (k, l) in self.lasting[..self.lasting_len as usize].iter().enumerate() {
                changes |= ((l.on >> i & 1) as u64) << k;
            }
        }
        match from {
            Zone::Library => {}
            Zone::Hand => self.known[self.objects[i as usize].owner as usize] |= 1 << i,
            _ => self.known.iter_mut().for_each(|k| *k |= 1 << i),
        }
        self.take(table, i);
        while changes != 0 {
            self.lasting[changes.trailing_zeros() as usize].on |= 1 << i;
            changes &= changes - 1;
        }
        let paid = self.paid[i as usize];
        self.forget(i);
        if matches!(from, Zone::Stack | Zone::Battlefield) {
            self.paid[i as usize] = paid;
        }
        let o = self.objects[i as usize];
        let card = &table.cards[o.card as usize];
        let to = if o.token && to != Zone::Battlefield && to != Zone::Stack && to != Zone::Command {
            Zone::Nowhere
        } else {
            to
        };
        let generation = o.generation.wrapping_add(1);
        let entering = to == Zone::Battlefield;
        self.stamp += 1;
        self.objects[i as usize] = Object {
            card: o.card,
            generation,
            zone: to,
            owner: o.owner,
            controller: if entering { o.under } else { o.owner },
            under: if entering { o.under } else { o.owner },
            token: o.token,
            stamp: self.stamp,
            since: self.turn,
            was: o.was,
            except: if o.token { o.except } else { [0; 2] },
            ..EMPTY
        };
        let owner = o.owner as usize;
        match to {
            Zone::Library => {
                self.library[owner].push(i);
            }
            Zone::Hand => {
                self.hand[owner].push(i);
                self.quick[owner] += card.quick_in_hand() as u8;
            }
            Zone::Graveyard => {
                self.graveyard[owner].push(i);
                self.undead[owner] += card.works_in_graveyard() as u8;
                if card.triggered.iter().any(|t| t.from_graveyard) {
                    self.count_card(table, card, 1);
                }
            }
            Zone::Battlefield => {
                let new = &mut self.objects[i as usize];
                new.sick = true;
                new.host = o.host;
                new.chosen = o.chosen;
                new.kicked = o.kicked;
                new.cast = o.cast;
                new.from_hand = o.from_hand;
                new.from_graveyard = o.from_graveyard;
                new.x = o.x;
                new.hasty = o.hasty;
                new.tapped = o.tapped;
                new.counters = o.counters;
                new.own = o.own;
                new.enters_as = o.enters_as;
                new.stun = o.stun;
                new.loyalty = card.loyalty as u16;
                self.battlefield.push(i);
                self.present(table, i);
                self.dirty = true;
            }
            Zone::Exile => self.exile.push(i),
            Zone::Command => {
                self.command.push(i);
                self.present(table, i);
            }
            Zone::Nowhere | Zone::Made | Zone::Stack => {}
        }
    }

    pub fn is_permanent_card(&self, table: &Table, i: u8) -> bool {
        self.card(table, i).is(ty::PERMANENT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn players_know_the_cards_they_saw_until_a_shuffle() {
        let table = Table {
            cards: vec![Card::default(); 60],
            ..Table::default()
        };
        let deck: Vec<u16> = (0..30).collect();
        let mut s = State::new(&table, [&deck, &deck], 0);
        assert_eq!(s.known, [0; 2]);
        // Back from the hand: only its owner has seen it.
        let own = s.hand[0][0];
        s.put(&table, own, Zone::Library);
        assert_eq!(s.known, [1 << own, 0]);
        // By way of the graveyard: both have.
        let both = s.hand[0][0];
        s.put(&table, both, Zone::Graveyard);
        s.put(&table, both, Zone::Library);
        assert!(s.known.iter().all(|k| k >> both & 1 == 1));
        // Drawn, it's still known.
        s.put(&table, both, Zone::Hand);
        s.shuffle(0);
        assert!(s.known.iter().all(|k| k >> both & 1 == 1));
        assert!(s.known.iter().all(|k| k >> own & 1 == 0));
    }
}
