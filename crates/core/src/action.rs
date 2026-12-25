//! Actions a player can take. Every `GameAction` names the acting player so
//! the engine can verify that it is that player's turn to act. An action
//! carries everything the engine needs, including how costs are paid, so a
//! single `apply` call performs the whole thing.

use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaType;
use crate::object::AttackTarget;
use crate::target::Target;
use serde::{Deserialize, Serialize};

/// The card a `CastSpell` or `PlayLand` plays: an object in the game,
/// written as its id (a number), or a card the acting player owns outside
/// the game (rule 400.11b: their sideboard), written `{"outside": n}`, the
/// card at index `n` of their `sideboard`, which only an effect allowing it
/// lets them play (rule 601.3: "you may play a card you own from outside
/// the game"; 305.1 for a land). Playing it brings it into the game: a
/// spell moves to the stack (601.2a), a land onto the battlefield.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(untagged)]
pub enum CardToPlay {
    /// An object in the game.
    Object(ObjectId),
    /// A card outside the game: an index into the acting player's
    /// `sideboard`.
    Outside { outside: usize },
}

impl CardToPlay {
    /// The card of the acting player's sideboard at `index` (rule 400.11b).
    pub fn outside(index: usize) -> CardToPlay {
        CardToPlay::Outside { outside: index }
    }
    /// The object it names, if it names one in the game.
    pub fn object(self) -> Option<ObjectId> {
        match self {
            CardToPlay::Object(id) => Some(id),
            CardToPlay::Outside { .. } => None,
        }
    }
    /// The sideboard index it names, if it names a card outside the game.
    pub fn outside_index(self) -> Option<usize> {
        match self {
            CardToPlay::Object(_) => None,
            CardToPlay::Outside { outside } => Some(outside),
        }
    }
}

impl From<ObjectId> for CardToPlay {
    fn from(id: ObjectId) -> Self {
        CardToPlay::Object(id)
    }
}

impl PartialEq<ObjectId> for CardToPlay {
    fn eq(&self, other: &ObjectId) -> bool {
        *self == CardToPlay::Object(*other)
    }
}

/// A mana ability to activate while paying a cost (rule 601.2g): the
/// `ability`-th ability of `source`, which must be a mana ability of a
/// permanent the paying player controls.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ManaSource {
    pub source: ObjectId,
    pub ability: usize,
    /// For abilities like "Add {B} or {R}": which mana to add.
    pub mana_choice: Option<ManaType>,
    /// Rules 602.2b / 605.3a: what the ability's own costs need named
    /// ("Sacrifice a creature: Add one mana of any color"), as in
    /// `Payment::additional`; empty when they need nothing. Mana in its cost
    /// is paid from the pool as it stands. The sources of a payment are
    /// activated in order, each paid for in full before the next, and all
    /// before the payment's other costs (601.2g-h): an object given up for
    /// one pays for nothing else (118.3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub costs: Vec<AdditionalCost>,
    /// Rule 107.4f: how many symbols of the mana in its cost are paid with 2
    /// life each (`Payment::phyrexian_life`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub life: u32,
}

impl ManaSource {
    pub fn new(source: ObjectId, ability: usize, mana_choice: Option<ManaType>) -> Self {
        ManaSource {
            source,
            ability,
            mana_choice,
            costs: vec![],
            life: 0,
        }
    }

    /// With what its own costs need named (see `costs`).
    pub fn paying(mut self, costs: Vec<AdditionalCost>) -> Self {
        self.costs = costs;
        self
    }
}

/// Additional or optional costs chosen while casting (rule 601.2b).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum AdditionalCost {
    /// Pay the kicker cost `times` times (rule 702.33); with more than one
    /// kicker cost, this is the first one listed.
    Kicker { times: u32 },
    /// Rule 702.33f: "Kicker [A] and/or [B]": pay the kicker cost at this
    /// position (0 for [A], 1 for [B]). Each may be paid once.
    KickerAt(usize),
    /// Sacrifice a permanent as an additional cost.
    Sacrifice(ObjectId),
    /// Discard a card as an additional cost.
    Discard(ObjectId),
    /// Reveal a card from hand as an additional cost.
    Reveal(ObjectId),
    /// Rule 701.4a: behold an object as a cost: a card revealed from your
    /// hand or a permanent you control, of the stated quality.
    Behold(ObjectId),
    /// Exile a permanent as an additional cost ("exile a creature you
    /// control").
    Exile(ObjectId),
    /// Creatures tapped to pay a "tap N untapped [filter]" cost.
    Tap(Vec<ObjectId>),
    /// Pay the surcharge that lets the spell be cast as though it had flash.
    FlashSurcharge,
    /// Rules 601.3 / 603.7g: the spell is cast as though it had flash by its
    /// own "you may cast this spell as though it had flash", not by another
    /// effect that allows it too, so what that ability says of casting it
    /// "any time a sorcery couldn't have been cast" applies. Costs nothing.
    /// Not named, another effect that allows it is used if there's one.
    OwnFlash,
    /// Rule 122.1: counters removed to pay a "remove N counters from ..."
    /// cost (`Cost::RemoveCountersFrom`): from each object, how many of
    /// which kind.
    RemoveCountersOfKind(Vec<(ObjectId, crate::object::CounterKind, u32)>),
    /// Rule 702.51: untapped creatures you control tapped to pay part of a
    /// convoke spell's total cost (the engine matches each to a mana it
    /// can pay: {1} or one of its colors).
    Convoke(Vec<ObjectId>),
    /// Rule 702.66: cards exiled from your graveyard to pay part of a delve
    /// spell's generic cost.
    Delve(Vec<ObjectId>),
    /// Rule 702.153a: the creature sacrificed to pay a casualty cost.
    Casualty(ObjectId),
    /// Not a cost: rules 106.1a / 605.3b: the colors, one per mana, that the
    /// mana ability `ability` of `source` ("add N mana in any combination of
    /// colors", `ManaProduce::AnyCombination`) adds, chosen as it's
    /// activated, whether it's activated to pay for this or on its own.
    ManaCombination {
        source: ObjectId,
        ability: usize,
        mana: Vec<ManaType>,
    },
    /// Not a cost: rules 605.3b / 106.12b: the type the mana ability
    /// `ability` of `source` itself has its player choose, where the
    /// mana it makes is replaced with "mana of a color of your choice
    /// instead" (that choice is `mana_choice`) and how much there is to
    /// replace depends on its own ("an amount of mana of that color equal to
    /// your devotion to that color"). Not named: the type making the most
    /// mana.
    OwnManaChoice {
        source: ObjectId,
        ability: usize,
        mana: ManaType,
    },
    /// Not a cost: rules 605.1b / 605.4a: as `source` is tapped for mana, the
    /// triggered mana ability of `by` that says its controller "may add"
    /// mana isn't to add it. Not named: it adds it.
    DeclineTriggeredMana { source: ObjectId, by: ObjectId },
    /// Not a cost: rules 106.1a / 605.3b: the mana chosen for the triggered
    /// mana abilities that trigger as `source` is tapped for mana ("its
    /// controller adds an additional one mana of any color"), in the order
    /// they trigger: one for each such ability that asks for a color (or for
    /// a type, "one mana of any type that land produced", after a land that
    /// produced several), and N for one adding "N mana in any combination of
    /// colors". Any not named is the land's own `mana_choice`.
    TriggeredManaChoice {
        source: ObjectId,
        mana: Vec<ManaType>,
    },
    /// Not a cost: rules 107.3a / 605.3b: the value chosen for X in the
    /// cost of the mana ability `ability` of `source` ("remove any number
    /// of charge counters: add {C} for each counter removed") activated
    /// while paying for this.
    ManaAbilityX {
        source: ObjectId,
        ability: usize,
        x: u32,
    },
    /// Rules 605.3a / 106.4: the player a mana ability of `source` ("choose
    /// a player. That player adds ...", `PlayerRef::ChosenForManaAbility`)
    /// adds its mana for, chosen as it's activated (while paying for this,
    /// or activated on its own). Not named: its controller.
    ManaAbilityPlayer {
        source: ObjectId,
        ability: usize,
        player: PlayerId,
    },
    /// Not a cost: rule 605.3b: the objects a mana ability of `source`
    /// chooses as it resolves ("reveal any number of creature cards ... from
    /// your hand. Add {G} for each card revealed this way": its
    /// `Effect::ChooseObjects`), named with the activation, since a mana
    /// ability asks nothing as it resolves. Not named: none.
    ManaAbilityChoice {
        source: ObjectId,
        ability: usize,
        objects: Vec<ObjectId>,
    },
    /// Rule 702.126a: untapped artifacts you control tapped to pay part of
    /// an improvise spell's total cost, {1} each.
    Improvise(Vec<ObjectId>),
    /// Rules 701.67a-b: untapped artifacts and creatures you control tapped
    /// to pay part of a waterbend cost, {1} each of its generic mana (and
    /// only of the waterbend cost's, even within a larger total cost).
    Waterbend(Vec<ObjectId>),
    /// Rule 702.194a: the untapped creatures you control, with total power
    /// at least the teamwork N, tapped to pay a teamwork cost; naming it
    /// declares the intention to pay it (702.194b: the spell is cast using
    /// teamwork).
    Teamwork(Vec<ObjectId>),
    /// A permanent you control returned to its owner's hand to pay a cost:
    /// the unblocked attacker a sneak cost returns (rule 702.190a), the
    /// tapped creature a web-slinging cost returns (702.188a).
    Return(ObjectId),
    /// Rules 118.3 / 601.2b / 602.2b: a card put into its owner's graveyard
    /// to pay a "put [a card an opponent owns from exile] into [that
    /// player's] graveyard" cost (`Cost::PutIntoGraveyard`).
    PutIntoGraveyard(ObjectId),
    /// Rules 701.3d / 602.2b: the attached Aura or Equipment that becomes
    /// unattached to pay an "unattach [permanent]" cost (`Cost::Unattach`).
    /// Not named: the only one there is.
    Unattach(ObjectId),
    /// Rule 701.68a: the creature you control that a blight cost puts its
    /// -1/-1 counters on.
    Blight(ObjectId),
    /// Rule 702.78a: the two untapped creatures you control, each sharing
    /// a color with the spell, tapped to pay a conspire cost (one entry per
    /// instance of conspire paid, 702.78b).
    Conspire(Vec<ObjectId>),
    /// Rule 702.174a: promise the spell's gift to this opponent (its
    /// optional additional cost, "you may choose an opponent").
    Gift(PlayerId),
    /// Rule 702.132a: ask this other player to help pay for the spell. The
    /// payment then names no mana: the caster is asked for the rest of the
    /// cost once that player has answered (`Decision::PayAssisted`).
    Assist(PlayerId),
    /// Rule 119.4: pay the life of a "pay N life or pay [mana]" cost
    /// (`Cost::LifeOrPay`) rather than the mana, or of a "discard a card or
    /// pay N life" cost (`Cost::DiscardOrLife`) rather than discard.
    PayLife,
    /// Rule 118.8b: pay the spell's optional additional cost ("As an
    /// additional cost to cast this spell, you may blight 1",
    /// `Ability::OptionalAdditionalCost`); the objects it needs are named as
    /// for any additional cost.
    OptionalCost,
    /// Rules 601.2b / 118.8: the object chosen for a "choose [filter]"
    /// cost (`Cost::ChooseObject`).
    Choose(ObjectId),
    /// Rule 601.2b: the creature type chosen for a "choose a creature type"
    /// cost (`Cost::ChooseCreatureType`).
    CreatureType(String),
    /// Rules 118.8 / 601.2b: pay the optional life cost the static ability
    /// of this permanent offers (`StaticAbility::OptionalLifeForReduction`,
    /// "as an additional cost to cast white permanent spells, you may pay
    /// 2 life"), getting its cost reduction; each permanent at most once.
    LifeForReduction(ObjectId),
    /// Rules 118.8 / 601.2b: pay `amount` generic mana for the optional
    /// cost the static ability of `source` offers
    /// (`StaticAbility::OptionalManaForCounters`, "as an additional cost to
    /// cast creature spells, you may pay any amount of mana"); each
    /// permanent at most once.
    ManaForCounters { source: ObjectId, amount: u32 },
    /// Rules 702.180a-b: the untapped creature you control tapped as a
    /// harmonize cost is paid (at most one, and only with
    /// `AlternativeCost::Harmonize`); the total cost is reduced by generic
    /// mana equal to its power.
    Harmonize(ObjectId),
    /// Rules 702.119a / 702.119c: the permanent sacrificed as the emerge
    /// cost is paid (exactly one, and only with `AlternativeCost::Emerge`);
    /// the total cost is reduced by generic mana equal to its mana value.
    Emerge(ObjectId),
    /// Rules 702.175a-b: pay the offspring cost of the card's offspring
    /// ability at this position (0 for its only one); each instance is
    /// paid separately, at most once.
    Offspring(usize),
    /// Rules 702.56a-b: pay the replicate cost of the spell's replicate
    /// ability at position `instance` (0 for its only one; abilities it has
    /// as it's cast, granted ones included) `times` times.
    Replicate { instance: usize, times: u32 },
    /// Rule 118.8: pay the spell's additional cost that may be paid any number
    /// of times (`Ability::RepeatableAdditionalCost`) at position `instance`
    /// (0 for its only one) `times` times.
    Repeatable { instance: usize, times: u32 },
    /// Rule 702.27a: pay the spell's buyback cost (the objects its other
    /// parts need named like any additional cost's).
    Buyback,
    /// Rule 702.47a: a card in hand revealed to splice it onto the spell,
    /// one entry for each card, in the order their effects will happen
    /// (702.47b). What the splice costs' parts other than mana need is named
    /// like any additional cost's, after what the spell's own costs need.
    Splice(ObjectId),
    /// Rule 702.48b: the permanent sacrificed for the spell's offering.
    Offering(ObjectId),
    /// Rule 701.59a: the cards exiled from your graveyard to pay a "collect
    /// evidence N" cost (`Cost::CollectEvidence`, or
    /// `EffectChoice::PayCost::collect_evidence` as an effect resolves),
    /// different cards with total mana value N or greater: one entry for
    /// each such cost, in the order the costs are paid (a spell's printed
    /// additional costs, optional one included, then the parts of the
    /// alternative cost it's cast for).
    CollectEvidence(Vec<ObjectId>),
    /// Rules 118.8 / 601.2b / 602.2b: which option of a cost with several
    /// options (`Cost::OneOf`) is paid, by position (0 the first listed);
    /// with several such costs, one entry each, in the order the costs are
    /// listed. The option is then paid like that cost alone, naming its
    /// objects as for it.
    OneOf(usize),
    /// Rules 602.2b / 701.26b: the tapped permanents you control untapped
    /// to pay an "untap N tapped [filter] you control" cost
    /// (`Cost::UntapMatching`).
    Untap(Vec<ObjectId>),
}

/// Rule 118.9: alternative costs.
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
pub enum AlternativeCost {
    /// Rule 702.34a: cast from the graveyard for the flashback cost; with
    /// several flashback abilities (its own and one granted to it),
    /// `Payment::alternative_instance` names which (118.9a).
    Flashback,
    /// The alternative cost printed on the card (`Ability::AlternativeCost`).
    Printed,
    /// "Without paying its mana cost" (rule 118.9), when an effect allows it.
    WithoutPayingManaCost,
    /// Rule 118.9: the alternative cost a resolving effect that lets the
    /// card be cast names, other than miracle's ("you may cast that card by
    /// discarding a card rather than paying its mana cost";
    /// `EffectChoice::CastIfAble::cost`): only as that effect resolves.
    Offered,
    /// Rule 702.94a: cast as its miracle trigger resolves, paying the
    /// miracle cost that trigger names (`EffectChoice::CastIfAble::cost`)
    /// rather than its mana cost.
    Miracle,
    /// Rules 702.35a-b: cast from exile as its madness trigger resolves,
    /// paying the madness cost that trigger names
    /// (`EffectChoice::CastIfAble::cost`) rather than its mana cost.
    Madness,
    /// Rule 702.190a: during your declare blockers step, the sneak cost,
    /// returning an unblocked attacker you control
    /// (`AdditionalCost::Return`).
    Sneak,
    /// Rule 702.188a: the web-slinging cost, returning a tapped creature you
    /// control (`AdditionalCost::Return`).
    WebSlinging,
    /// Rule 702.74a: the evoke cost (the permanent is sacrificed as it
    /// enters).
    Evoke,
    /// Rule 118.9: an alternative cost a static ability of a permanent you
    /// control allows for an ability you activate ("you may pay {0} rather
    /// than pay the equip cost of the first equip ability you activate
    /// each turn", `StaticAbility::AlternativeActivationCost`).
    Allowed,
    /// Rule 702.185a: cast from hand for its warp cost (or from wherever an
    /// ability lets it be cast "using its warp ability").
    Warp,
    /// Rule 702.187b: cast from the graveyard for its mayhem cost, having
    /// been discarded this turn.
    Mayhem,
    /// Rule 701.65a: an airbent card cast from exile by paying {2}.
    Airbend,
    /// Rule 702.143a: a foretold card cast from exile for its foretell cost
    /// after the turn it was foretold.
    Foretell,
    /// Rule 118.9: "pay life equal to its mana value rather than pay its
    /// mana cost", the alternative cost an effect letting the card be played
    /// requires (118.9b); X in its mana cost counts as the X chosen (202.3e).
    LifeEqualToManaValue,
    /// Rules 118.9 / 701.67a: "by waterbending {X} rather than paying its
    /// mana cost, where X is its mana value", the alternative cost an effect
    /// letting the card be cast requires (118.9b); its permanents tapped are
    /// in `AdditionalCost::Waterbend`.
    WaterbendManaValue,
    /// Rules 702.37a / 702.37c: cast face down as a 2/2 creature for {3},
    /// using its morph or megamorph ability. Turning a face-down permanent
    /// face up (`GameAction::TurnFaceUp`): for its morph cost (702.37e).
    Morph,
    /// Rules 702.168a-b: cast face down as a 2/2 creature with ward {2} for
    /// {3}, using its disguise ability. Turning a face-down permanent face
    /// up: for its disguise cost (702.168d).
    Disguise,
    /// Rule 702.176a: the impending cost (the permanent enters with time
    /// counters and isn't a creature while it has one).
    Impending,
    /// Rule 702.103a: cast bestowed for its bestow cost: an Aura spell with
    /// enchant creature, targeting the creature it will enchant.
    Bestow,
    /// Rule 702.140a: cast for its mutate cost: a mutating creature spell,
    /// targeting a non-Human creature with the same owner.
    Mutate,
    /// Rule 702.180a: cast from the graveyard for its harmonize cost, with
    /// up to one creature tapped to reduce it (`AdditionalCost::Harmonize`).
    Harmonize,
    /// Rule 702.119a: the emerge cost, sacrificing a creature
    /// (`AdditionalCost::Emerge`) whose mana value reduces it; with several
    /// emerge abilities (its own and one granted to it),
    /// `Payment::alternative_instance` names which (118.9a).
    Emerge,
    /// Rule 702.152a: cast for its blitz cost (from wherever it may be
    /// cast; from the graveyard with "using its blitz ability"): the
    /// permanent has haste and "when this creature dies, draw a card" and
    /// is sacrificed at the beginning of the next end step.
    Blitz,
    /// Rule 702.173a: the freerunning cost, if an Assassin creature its
    /// caster controlled dealt combat damage to a player this turn; with
    /// several freerunning abilities (its own and one granted to it),
    /// `Payment::alternative_instance` names which (118.9a).
    Freerunning,
    /// Rule 702.109a: cast for its dash cost: the permanent has
    /// haste and returns to its owner's hand at the beginning of the next
    /// end step.
    Dash,
    /// Rule 702.146a: cast transformed from the graveyard for the disturb
    /// cost.
    Disturb,
    /// Rule 702.162a: cast converted (with its back face up) for its More
    /// Than Meets the Eye cost, from wherever it may be cast.
    MoreThanMeetsTheEye,
    /// Rule 702.138a: cast from the graveyard for its escape cost, exiling
    /// the other cards that cost names (`AdditionalCost::Exile`).
    Escape,
    /// Rule 702.148a: the cleave cost; the spell has its cleaved text
    /// (702.148b).
    Cleave,
    /// Rule 702.96a: the overload cost; the spell has its overloaded text,
    /// "each" for "target" (702.96b-c), and no targets.
    Overload,
    /// Rule 702.196a: cast from the graveyard for its beam me up cost,
    /// returning a creature you control to its owner's hand
    /// (`AdditionalCost::Return`); with several beam me up abilities,
    /// `Payment::alternative_instance` names which (118.9a).
    BeamMeUp,
}

/// How a player pays for a spell or ability. Mana abilities listed in
/// `mana_sources` are activated first (in order), then the mana cost is paid
/// from the pool, so mana already floating in the pool can be used too.
/// Everything is validated before anything is paid: a payment that would
/// come up short leaves the state untouched.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Payment {
    pub mana_sources: Vec<ManaSource>,
    pub additional: Vec<AdditionalCost>,
    /// Rule 118.9: an alternative cost, such as flashback.
    pub alternative: Option<AlternativeCost>,
    /// Rules 118.9a / 601.2b: when the spell has several abilities giving
    /// that alternative cost (its own sneak and one granted to it), which
    /// one is announced: the index among them, in the order of its
    /// abilities as it's cast (its own first). `None` is the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative_instance: Option<usize>,
    /// Rule 107.4f: how many of the cost's symbols are paid with 2 life
    /// each instead of mana (the rest are paid with mana): its Phyrexian
    /// mana symbols (hybrid Phyrexian ones such as {R/G/P} included), and
    /// those an effect lets the player pay life for
    /// (`StaticAbility::PayLifeForMana`). `life_for` says which.
    #[serde(default)]
    pub phyrexian_life: u32,
    /// Rule 118.13: the symbols of the cost paid with life, as many as
    /// `phyrexian_life`, when it matters which ({G/P} or {U/P}, {B} or
    /// {B/P}). Empty: the first of `ManaCost::life_symbols`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub life_for: Vec<crate::mana::ManaSymbol>,
    /// Rules 106.4 and 601.2g-h: which mana in the pool pays the cost is
    /// the player's choice. `Some` names exactly the units that pay the mana
    /// cost, as positions in the player's `ManaPool::units` once the
    /// `mana_sources` above have been activated (their mana is appended, so
    /// mana already floating keeps its position). `None` lets the engine
    /// choose, spending the mana the player needs least for their other
    /// cards.
    #[serde(default)]
    pub pool: Option<Vec<usize>>,
    /// Rules 107.3 / 601.2h: for a spell that says what mana may be spent on
    /// X ("spend only black and/or red mana on X") and counts it ("the
    /// amount of {B} spent on X"), the color of each mana spent on X, as
    /// many as X is (less what a cost reduction cut). Empty lets the engine
    /// choose: as much as can be of the first color allowed, in WUBRG order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub x_colors: Vec<crate::mana::Color>,
    /// Rule 118.12: for a cost that may be paid any number of times
    /// ("you may pay {1}{W} any number of times",
    /// `ResolutionCost::ManaAnyNumberOfTimes`), how many times it's paid.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub times: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl Payment {
    /// What `pick` takes of the named parts of the payment, in order.
    pub(crate) fn each<T>(&self, pick: impl Fn(&AdditionalCost) -> Option<T>) -> Vec<T> {
        self.additional.iter().filter_map(pick).collect()
    }

    /// Pay entirely from mana already in the pool.
    pub fn from_pool() -> Self {
        Payment::default()
    }

    /// Activate the first ability (the usual `{T}: Add ...`) of each source.
    pub fn tap(sources: &[ObjectId]) -> Self {
        Payment {
            mana_sources: sources
                .iter()
                .map(|s| ManaSource::new(*s, 0, None))
                .collect(),
            additional: vec![],
            alternative: None,
            alternative_instance: None,
            phyrexian_life: 0,
            life_for: vec![],
            pool: None,
            x_colors: vec![],
            times: 0,
        }
    }

    /// Pay from the pool with exactly the units at these positions (see
    /// `pool`).
    pub fn with_pool(mut self, units: Vec<usize>) -> Self {
        self.pool = Some(units);
        self
    }

    /// Pay a cost that may be paid any number of times this many times
    /// (rule 118.12; see `times`).
    pub fn times(mut self, times: u32) -> Self {
        self.times = times;
        self
    }
}

/// Client conveniences `apply` performs after a legal action. They never
/// change what is legal; they only save the client from sending actions
/// whose outcome it has already decided. Missing fields deserialize to their
/// defaults, so clients can send `{}`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub struct ApplyFlags {
    /// Players whose priority is passed for them automatically (rule 117.3d):
    /// after the action, whenever one of them would hold priority with no
    /// decision pending, they pass. Decisions such as declaring blockers are
    /// still asked of them. While another player controls one (rule 724.5),
    /// it's whether that player is listed that counts.
    pub auto_pass: Vec<PlayerId>,
}

impl ApplyFlags {
    /// No conveniences: `apply` does exactly the one action.
    pub const NONE: ApplyFlags = ApplyFlags {
        auto_pass: Vec::new(),
    };

    /// Pass priority automatically for `players`.
    pub fn auto_pass(players: &[PlayerId]) -> Self {
        ApplyFlags {
            auto_pass: players.to_vec(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AttackDeclaration {
    pub attacker: ObjectId,
    pub target: AttackTarget,
}

/// Rules 702.154a-c / 508.1g: as `attacker` attacks, it enlists
/// `creature`: the optional cost of one of its enlist abilities, tapping an
/// untapped creature its controller controls that isn't attacking (and
/// isn't `attacker`), with haste or under their control continuously since
/// the turn began. Rule 702.154d: an attacker with several instances of
/// enlist may be named once for each, each with another creature.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct EnlistDeclaration {
    pub attacker: ObjectId,
    pub creature: ObjectId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BlockDeclaration {
    pub blocker: ObjectId,
    pub attacker: ObjectId,
}

/// Part of a creature's combat damage assignment (rule 510.1): `amount`
/// damage to `target`, a creature it's blocked by or what it's attacking.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DamageAssignment {
    pub target: Target,
    pub amount: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum GameAction {
    /// Rule 117.3: pass priority.
    PassPriority { player: PlayerId },
    /// Rule 305: play a land from hand (a special action, rule 116.2a), or
    /// from another zone an effect allows. Build it with
    /// `GameAction::play_land`. Rule 400.11b: `card` may name a card the
    /// player owns outside the game (`CardToPlay::Outside`) an effect lets
    /// them play.
    PlayLand {
        player: PlayerId,
        card: CardToPlay,
        /// Rule 712.9: play a modal double-faced card's back face as the
        /// land (it enters with that face up); otherwise its front face.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        back_face: bool,
        /// Rule 601.3: with several effects letting the player play the card, the one
        /// they play it by: the object whose ability or effect it is (the card
        /// itself for its own ability), as `PlayableCard::permissions` lists
        /// them. Only that one's terms apply, and only its uses are used up.
        /// `None` leaves it to the engine, which prefers one that isn't
        /// limited.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        permission: Option<ObjectId>,
    },
    /// Rule 702.170a: plot a card from hand (or, 702.170f, from where a
    /// static ability lets its plot ability work: the top of the library),
    /// exiling it and paying its plot cost (a special action, 702.170b).
    /// `payment` pays the plot cost. Build it with `GameAction::plot`.
    Plot {
        player: PlayerId,
        card: ObjectId,
        payment: Payment,
        /// When the card has several plot abilities (its own and one a
        /// static ability grants it), which one is used: the index among
        /// them, in the order of its abilities (its own first). `None` is
        /// the first.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ability: Option<usize>,
        /// Rule 107.3d: the value chosen for an X in the plot cost (a plot
        /// cost equal to a mana cost with {X}).
        #[serde(default, skip_serializing_if = "is_zero")]
        x: u32,
    },
    /// Rule 702.62a: suspend a card from hand: pay its suspend cost and
    /// exile it with N time counters on it (a special action, 116.2f), any
    /// time its owner could begin to cast it (702.62c). `payment` pays the
    /// suspend cost. Build it with `GameAction::suspend`.
    Suspend {
        player: PlayerId,
        card: ObjectId,
        payment: Payment,
        /// Rule 107.3: the value chosen for X in "Suspend X—[cost]" (the
        /// number of time counters too; "X can't be 0").
        #[serde(default, skip_serializing_if = "is_zero")]
        x: u32,
    },
    /// Rule 702.143a: foretell a card from hand, exiling it face down and
    /// paying {2} (a special action, 702.143b), any time you have priority
    /// during your turn. `payment` pays the {2}.
    Foretell {
        player: PlayerId,
        card: ObjectId,
        payment: Payment,
    },
    /// Rules 116.2b / 708.7: turn a face-down permanent you control face up,
    /// a special action any time you have priority: `payment.alternative`
    /// says which cost is paid: `Morph` its morph cost (702.37e), `Disguise`
    /// its disguise cost (702.168d), none its mana cost (a manifested or
    /// cloaked creature card, 701.40b, 701.58b).
    TurnFaceUp {
        player: PlayerId,
        permanent: ObjectId,
        payment: Payment,
        /// Rules 702.168e / 107.3: the value chosen for an X in the cost
        /// paid (a disguise cost with {X}); the permanent's other
        /// abilities refer to it.
        #[serde(default, skip_serializing_if = "is_zero")]
        x: u32,
    },
    /// Rules 116.2g / 702.139a: pay {3} and put your revealed companion
    /// from outside the game into your hand, a special action any time you
    /// could cast a sorcery, once per game. `payment` pays the {3}.
    PutCompanionIntoHand { player: PlayerId, payment: Payment },
    /// Rules 116.2c / 116.2d: take the special action an effect allows or
    /// a static ability offers (`GameState::all_special_actions()[index]`),
    /// paying its cost.
    TakeSpecialAction {
        player: PlayerId,
        index: usize,
        payment: Payment,
    },
    /// Rule 601: cast a spell from hand (or from another zone an effect
    /// allows, 601.3; rule 400.11b: `card` may name a card the player owns
    /// outside the game, `CardToPlay::Outside`). `x` is the value chosen for
    /// each X in the cost (rule 107.3b: the caster chooses it; 107.1b: never
    /// negative); `payment` says how the total cost is paid.
    CastSpell {
        player: PlayerId,
        card: CardToPlay,
        targets: Vec<Target>,
        x: u32,
        payment: Payment,
        /// Rule 700.2a: the chosen mode of a modal spell, else `None`.
        mode: Option<usize>,
        /// Rule 700.2d: for a spell that chooses more than one mode
        /// ("Choose two —"), the chosen modes in the order written (rule
        /// 608.2c; `mode` is then `None`); empty otherwise.
        #[serde(default)]
        modes: Vec<usize>,
        /// Rule 712.8b: cast a modal double-faced card's back face
        /// (otherwise a double-faced card is cast front face up, 712.8).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        back_face: bool,
        /// Rules 716.3 / 721.3: cast an adventurer card as its Adventure, or
        /// an omen card as its Omen (the spell has only the inset spell's
        /// characteristics, 716.3b / 721.3b); `false` casts it normally.
        #[serde(default)]
        adventure: bool,
        /// Rule 709.3: which half of a split card (a Room) is cast; only
        /// that half is evaluated and put on the stack (709.3a-b). Required
        /// for a split card, `None` for any other.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        half: Option<crate::card::SplitHalf>,
        /// Rule 702.102a: cast a split card with fuse from its owner's hand
        /// as both halves, a fused split spell (`half` is then `None`); its
        /// targets are the left half's, then the right half's.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        fused: bool,
        /// Rules 702.160a / 719.3: cast a prototype card prototyped: the
        /// spell and the permanent it becomes have its prototype's mana
        /// cost, power and toughness and that cost's colors (719.3b);
        /// `false` casts it normally.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        prototyped: bool,
        /// Rule 601.3: cast from where a "permanent spell of each permanent
        /// type" permission allows (Muldrotha), the permanent type this
        /// spell counts as, for a card with several such types still
        /// unused (`CastInfo::permanent_types`; "choose one as you play
        /// it"); or, by an effect's "for each nonland card type, you may cast
        /// a spell of that type from among them", the card type it counts
        /// as. `None` when there's nothing to choose.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        permanent_type: Option<crate::card::CardType>,
        /// Rule 601.3: with several effects letting the player cast the card, the one
        /// they cast it by: the object whose ability or effect it is (the card
        /// itself for its own ability), as `CastInfo::permissions` lists
        /// them. Only that one's terms apply, and only its uses are used up.
        /// `None` leaves it to the engine, which prefers one that isn't
        /// limited.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        permission: Option<ObjectId>,
    },
    /// Rules 709.5e / 116.2m: unlock the locked `door` of a Room you
    /// control by paying that half's mana cost (its "unlock cost"), a
    /// special action any time you have priority with an empty stack in a
    /// main phase of your turn. `payment` pays the unlock cost.
    Unlock {
        player: PlayerId,
        permanent: ObjectId,
        door: crate::card::SplitHalf,
        payment: Payment,
    },
    /// Rule 602: activate the `ability`-th ability (index into the card's
    /// ability list) of a permanent you control. Mana abilities resolve
    /// immediately; everything else goes on the stack.
    ActivateAbility {
        player: PlayerId,
        source: ObjectId,
        /// Which of `source`'s abilities: an index into every ability the
        /// object has now (printed, granted, keywords, statics and triggers
        /// included; `GameState::abilities_of`), not only its activated ones.
        ability: usize,
        targets: Vec<Target>,
        payment: Payment,
        /// For mana abilities like "Add {B} or {R}": which mana to add.
        mana_choice: Option<ManaType>,
        /// The value chosen for X in the ability's cost (rules 107.3, 107.3k:
        /// chosen as the ability is activated).
        x: u32,
        /// Rule 700.2a: the chosen mode of a modal activated ability, else
        /// `None`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mode: Option<usize>,
    },
    /// Rule 508.1: answer a `Decision::DeclareAttackers`. Empty = no attack.
    /// `payment` pays the total cost to attack, if any (rules 508.1h-j:
    /// e.g. "creatures can't attack you unless their controller pays {2}
    /// for each creature"); it defaults to nothing. `enlist` names the
    /// optional costs to attack chosen for enlist abilities (rules 508.1g,
    /// 702.154a): which creature each attacker enlists; none by default.
    /// `exert` names the attackers exerted as they attack, paying the
    /// optional cost of "you may exert this creature as it attacks" (rules
    /// 508.1g, 701.43d); none by default. `bands` announces which attackers
    /// are banded together (rules 508.1e, 702.22c), each band its creatures;
    /// none by default.
    DeclareAttackers {
        player: PlayerId,
        attackers: Vec<AttackDeclaration>,
        #[serde(default)]
        payment: Payment,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        enlist: Vec<EnlistDeclaration>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        exert: Vec<ObjectId>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        bands: Vec<Vec<ObjectId>>,
    },
    /// Rule 509.1: answer a `Decision::DeclareBlockers`. Empty = no blocks.
    /// `payment` pays the total cost to block, if any (rules 509.1d-f);
    /// it defaults to nothing.
    DeclareBlockers {
        player: PlayerId,
        blockers: Vec<BlockDeclaration>,
        #[serde(default)]
        payment: Payment,
    },
    /// Rules 510.1c / 702.19b: answer a `Decision::AssignCombatDamage` by
    /// dividing the attacker's combat damage. The amounts must add up to
    /// the damage it assigns.
    AssignCombatDamage {
        player: PlayerId,
        assignment: Vec<DamageAssignment>,
    },
    /// Answer a decision that asks for a set of objects (discard, put on
    /// bottom of library, legend rule).
    ChooseObjects {
        player: PlayerId,
        objects: Vec<ObjectId>,
    },
    /// Answer a `Decision::TriggerTargets`. Like every action's `targets`,
    /// one per target spec in order; `Target::Unchosen` leaves an optional
    /// one before a chosen one unchosen (rule 601.2c).
    ChooseTargets {
        player: PlayerId,
        targets: Vec<Target>,
    },
    /// Answer a yes/no or multiple-choice question asked during resolution
    /// (`Decision::EffectChoice` with an `Optional` choice): 1 = yes, 0 = no.
    ChooseOption { player: PlayerId, option: usize },
    /// Answer a `Decision::EffectChoice` asking whether to pay a cost
    /// (rule 118.12): `Some(payment)` pays it (mana sources may be activated,
    /// rule 608.2g), `None` declines.
    PayCost {
        player: PlayerId,
        payment: Option<Payment>,
    },
    /// Answer a `Decision::EnterChoice` asking for a creature type or a
    /// card name (rule 614.12a) with that name.
    ChooseName { player: PlayerId, name: String },
    /// Rule 103.5: keep the opening hand.
    KeepHand { player: PlayerId },
    /// Rule 103.5: take a mulligan.
    Mulligan { player: PlayerId },
    /// Rule 104.3a: concede.
    Concede { player: PlayerId },
    /// Rule 616.1e: `action`, with the players' own order for replacement
    /// effects at some of the choices it involves. The engine applies
    /// replacement effects in its default order and lists the choices where
    /// the order mattered in `GameState::replacement_choices`; to choose
    /// differently, resend the same action from the same previous state
    /// wrapped in this (build it with `GameAction::replacement_order`).
    /// Every other choice keeps the default. An override for a choice the
    /// action doesn't make, or an order that isn't a permutation of that
    /// choice's effects, is refused. `action` can't itself be a
    /// `WithReplacementOrder`.
    WithReplacementOrder {
        action: Box<GameAction>,
        /// Per choice (`ReplacementChoice::index`), the order wanted.
        #[serde(default)]
        replacement_order: Vec<ReplacementOrder>,
    },
}

/// Rule 616.1e: the order a player wants for one replacement-effect choice
/// (`GameState::replacement_choices`), for `GameAction::WithReplacementOrder`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ReplacementOrder {
    /// The `ReplacementChoice::index` of the choice, as numbered in the
    /// result of the same action without this override (choices before it
    /// are made the same way, so it's the same choice).
    pub choice: usize,
    /// The effects in the order to apply them, as positions in that
    /// choice's `effects` list: a permutation of `0..effects.len()`.
    pub order: Vec<usize>,
}

impl GameAction {
    /// Rules 601.2b, 601.2h: a spell's or an ability's costs are chosen
    /// before any is paid, so what the payment says of them (kicked, the
    /// optional cost paid) comes before the objects that pay them, however
    /// a client listed the two: the same choices are the same action, also
    /// where a state keeps it (`GameState::under_way`).
    pub(crate) fn with_choices_before_payments(mut self) -> Self {
        if let GameAction::WithReplacementOrder { action, .. } = &mut self {
            **action = (**action).clone().with_choices_before_payments();
        }
        if let GameAction::CastSpell { payment, .. } | GameAction::ActivateAbility { payment, .. } =
            &mut self
        {
            payment.additional.sort_by_key(|cost| {
                !matches!(
                    cost,
                    AdditionalCost::Kicker { .. }
                        | AdditionalCost::KickerAt(_)
                        | AdditionalCost::FlashSurcharge
                        | AdditionalCost::OwnFlash
                        | AdditionalCost::PayLife
                        | AdditionalCost::OptionalCost
                        | AdditionalCost::Buyback
                )
            });
        }
        self
    }

    /// Rule 601.2c: `Target::Unchosen` only holds a place before a chosen
    /// target; at the end of the list it says nothing, so it's dropped
    /// (optional specs at the end are simply left unfilled).
    pub(crate) fn without_trailing_unchosen_targets(mut self) -> Self {
        if let GameAction::CastSpell { targets, .. }
        | GameAction::ActivateAbility { targets, .. }
        | GameAction::ChooseTargets { targets, .. } = &mut self
        {
            while targets.last() == Some(&Target::Unchosen) {
                targets.pop();
            }
        }
        self
    }

    pub fn player(&self) -> PlayerId {
        match self {
            GameAction::PassPriority { player }
            | GameAction::PlayLand { player, .. }
            | GameAction::Plot { player, .. }
            | GameAction::Foretell { player, .. }
            | GameAction::Suspend { player, .. }
            | GameAction::TurnFaceUp { player, .. }
            | GameAction::Unlock { player, .. }
            | GameAction::TakeSpecialAction { player, .. }
            | GameAction::PutCompanionIntoHand { player, .. }
            | GameAction::CastSpell { player, .. }
            | GameAction::ActivateAbility { player, .. }
            | GameAction::DeclareAttackers { player, .. }
            | GameAction::DeclareBlockers { player, .. }
            | GameAction::AssignCombatDamage { player, .. }
            | GameAction::ChooseObjects { player, .. }
            | GameAction::ChooseTargets { player, .. }
            | GameAction::ChooseOption { player, .. }
            | GameAction::PayCost { player, .. }
            | GameAction::ChooseName { player, .. }
            | GameAction::KeepHand { player }
            | GameAction::Mulligan { player }
            | GameAction::Concede { player } => *player,
            GameAction::WithReplacementOrder { action, .. } => action.player(),
        }
    }

    /// Rule 616.1e: this action, with these orders for replacement-effect
    /// choices (see `GameAction::WithReplacementOrder`); replaces any given
    /// before. An empty list leaves the action as it is.
    pub fn replacement_order(self, replacement_order: Vec<ReplacementOrder>) -> Self {
        let action = match self {
            GameAction::WithReplacementOrder { action, .. } => *action,
            other => other,
        };
        if replacement_order.is_empty() {
            return action;
        }
        GameAction::WithReplacementOrder {
            action: Box::new(action),
            replacement_order,
        }
    }

    pub fn pass(player: PlayerId) -> Self {
        GameAction::PassPriority { player }
    }

    /// Start building a `CastSpell` of `card` by `player`: no targets, no
    /// mode, X = 0, paid from the pool, front face, not as an Adventure.
    /// Set what differs, then `.build()`. `card` is an `ObjectId`, or a
    /// `CardToPlay` (`CardToPlay::outside(n)`: a card outside the game, 400.11b).
    pub fn cast(player: PlayerId, card: impl Into<CardToPlay>) -> CastSpellBuilder {
        CastSpellBuilder {
            player,
            card: card.into(),
            targets: vec![],
            x: 0,
            payment: Payment::default(),
            mode: None,
            modes: vec![],
            back_face: false,
            adventure: false,
            half: None,
            fused: false,
            prototyped: false,
            permanent_type: None,
            permission: None,
        }
    }

    /// Rule 305.1: `player` plays the land `card`, its front face (rule
    /// 712.9: `.back_face(true)` plays a modal double-faced card's back
    /// face). Set what differs, then `.build()`. `card` is an `ObjectId`,
    /// or a `CardToPlay` (`CardToPlay::outside(n)`: a card outside the game,
    /// 400.11b).
    pub fn play_land(player: PlayerId, card: impl Into<CardToPlay>) -> PlayLandBuilder {
        PlayLandBuilder {
            player,
            card: card.into(),
            back_face: false,
            permission: None,
        }
    }

    /// Rule 702.170a: `player` plots `card`, paying its plot cost with
    /// `payment` (from the pool by default), with its first plot ability.
    pub fn plot(player: PlayerId, card: ObjectId) -> PlotBuilder {
        PlotBuilder {
            player,
            card,
            payment: Payment::default(),
            ability: None,
            x: 0,
        }
    }

    /// Rule 702.62a: `player` suspends `card` from hand, paying its
    /// suspend cost with `payment` (from the pool by default), X = 0.
    pub fn suspend(player: PlayerId, card: ObjectId) -> SuspendBuilder {
        SuspendBuilder {
            player,
            card,
            payment: Payment::default(),
            x: 0,
        }
    }

    /// Rules 116.2b / 708.7: `player` turns their face-down `permanent`
    /// face up, paying with `payment` (from the pool by default; its
    /// `alternative` says which cost), X = 0.
    pub fn turn_face_up(player: PlayerId, permanent: ObjectId) -> TurnFaceUpBuilder {
        TurnFaceUpBuilder {
            player,
            permanent,
            payment: Payment::default(),
            x: 0,
        }
    }

    /// Rules 709.5e / 116.2m: `player` unlocks the locked `door` of the
    /// Room `permanent`, paying its unlock cost with `payment`.
    /// Rules 116.2g / 702.139a: put your companion into your hand, paying
    /// {3} with `payment`.
    pub fn companion(player: PlayerId, payment: Payment) -> Self {
        GameAction::PutCompanionIntoHand { player, payment }
    }

    pub fn unlock(
        player: PlayerId,
        permanent: ObjectId,
        door: crate::card::SplitHalf,
        payment: Payment,
    ) -> Self {
        GameAction::Unlock {
            player,
            permanent,
            door,
            payment,
        }
    }

    /// Start building an `ActivateAbility` of `source`'s `ability`-th
    /// ability by `player`: no targets, paid from the pool, no mana choice,
    /// X = 0. Set what differs, then `.build()`.
    pub fn activate(player: PlayerId, source: ObjectId, ability: usize) -> ActivateAbilityBuilder {
        ActivateAbilityBuilder {
            player,
            source,
            ability,
            targets: vec![],
            payment: Payment::default(),
            mana_choice: None,
            x: 0,
            mode: None,
        }
    }

    /// Start building a `DeclareAttackers` answer (no attack cost paid by
    /// default). Set what differs, then `.build()`.
    pub fn declare_attackers(
        player: PlayerId,
        attackers: Vec<AttackDeclaration>,
    ) -> DeclareAttackersBuilder {
        DeclareAttackersBuilder {
            player,
            attackers,
            payment: Payment::default(),
            enlist: vec![],
            exert: vec![],
            bands: vec![],
        }
    }

    /// Start building a `DeclareBlockers` answer (no block cost paid by
    /// default). Set what differs, then `.build()`.
    pub fn declare_blockers(
        player: PlayerId,
        blockers: Vec<BlockDeclaration>,
    ) -> DeclareBlockersBuilder {
        DeclareBlockersBuilder {
            player,
            blockers,
            payment: Payment::default(),
        }
    }
}

// Builders for the actions with many optional parts, so that adding an
// option (with its default here) never changes the code that builds one.

/// Builds a `GameAction::CastSpell`; see `GameAction::cast`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "call .build() to get the GameAction"]
pub struct CastSpellBuilder {
    player: PlayerId,
    card: CardToPlay,
    targets: Vec<Target>,
    x: u32,
    payment: Payment,
    mode: Option<usize>,
    modes: Vec<usize>,
    back_face: bool,
    adventure: bool,
    half: Option<crate::card::SplitHalf>,
    fused: bool,
    prototyped: bool,
    permanent_type: Option<crate::card::CardType>,
    permission: Option<ObjectId>,
}

impl CastSpellBuilder {
    pub fn targets(mut self, targets: Vec<Target>) -> Self {
        self.targets = targets;
        self
    }
    pub fn x(mut self, x: u32) -> Self {
        self.x = x;
        self
    }
    pub fn payment(mut self, payment: Payment) -> Self {
        self.payment = payment;
        self
    }
    /// The chosen mode of a modal spell (a `usize` or an `Option<usize>`).
    pub fn mode(mut self, mode: impl Into<Option<usize>>) -> Self {
        self.mode = mode.into();
        self
    }
    /// The chosen modes of a spell that chooses more than one, in the order
    /// written (rule 608.2c), their targets in the same order.
    pub fn modes(mut self, modes: Vec<usize>) -> Self {
        self.modes = modes;
        self
    }
    /// Whether to cast a modal double-faced card's back face.
    pub fn back_face(mut self, back_face: bool) -> Self {
        self.back_face = back_face;
        self
    }
    /// Whether to cast an adventurer card as its Adventure (rule 716.3).
    pub fn adventure(mut self, adventure: bool) -> Self {
        self.adventure = adventure;
        self
    }
    /// Whether to cast an omen card as its Omen (rule 721.3): the same
    /// choice as `adventure`, the inset spell.
    pub fn omen(self, omen: bool) -> Self {
        self.adventure(omen)
    }
    /// Which half of a split card (a Room) to cast (rule 709.3).
    pub fn half(mut self, half: crate::card::SplitHalf) -> Self {
        self.half = Some(half);
        self
    }
    /// Cast a split card with fuse as both halves, a fused split spell
    /// (rule 702.102a).
    pub fn fused(mut self) -> Self {
        self.fused = true;
        self
    }
    /// Cast it fused or not (`fused`), as a client's choice says.
    pub fn fused_if(mut self, fused: bool) -> Self {
        self.fused = fused;
        self
    }
    /// Cast a prototype card prototyped (rules 702.160a, 719.3).
    pub fn prototyped(mut self) -> Self {
        self.prototyped = true;
        self
    }
    /// Cast it prototyped or not (`prototyped`), as a client's choice says.
    pub fn prototyped_if(mut self, prototyped: bool) -> Self {
        self.prototyped = prototyped;
        self
    }
    /// The permanent type the spell counts as for a "permanent spell of
    /// each permanent type" permission (rule 601.3, Muldrotha).
    pub fn permanent_type(mut self, card_type: impl Into<Option<crate::card::CardType>>) -> Self {
        self.permanent_type = card_type.into();
        self
    }
    /// The object whose ability or effect lets it be cast, with several to
    /// choose from (rule 601.3).
    pub fn permission(mut self, source: impl Into<Option<ObjectId>>) -> Self {
        self.permission = source.into();
        self
    }
    pub fn build(self) -> GameAction {
        GameAction::CastSpell {
            player: self.player,
            card: self.card,
            targets: self.targets,
            x: self.x,
            payment: self.payment,
            mode: self.mode,
            modes: self.modes,
            back_face: self.back_face,
            adventure: self.adventure,
            half: self.half,
            fused: self.fused,
            prototyped: self.prototyped,
            permanent_type: self.permanent_type,
            permission: self.permission,
        }
    }
}

impl From<CastSpellBuilder> for GameAction {
    fn from(b: CastSpellBuilder) -> Self {
        b.build()
    }
}

/// Builds a `GameAction::PlayLand`; see `GameAction::play_land`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "call .build() to get the GameAction"]
pub struct PlayLandBuilder {
    player: PlayerId,
    card: CardToPlay,
    back_face: bool,
    permission: Option<ObjectId>,
}

impl PlayLandBuilder {
    /// Rule 712.9: play the modal double-faced card's back face.
    pub fn back_face(mut self, back_face: bool) -> Self {
        self.back_face = back_face;
        self
    }
    /// The object whose ability or effect lets it be played, with several
    /// to choose from (rule 601.3).
    pub fn permission(mut self, source: impl Into<Option<ObjectId>>) -> Self {
        self.permission = source.into();
        self
    }
    pub fn build(self) -> GameAction {
        GameAction::PlayLand {
            player: self.player,
            card: self.card,
            back_face: self.back_face,
            permission: self.permission,
        }
    }
}

impl From<PlayLandBuilder> for GameAction {
    fn from(b: PlayLandBuilder) -> Self {
        b.build()
    }
}

/// Builds a `GameAction::Plot`; see `GameAction::plot`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "call .build() to get the GameAction"]
pub struct PlotBuilder {
    player: PlayerId,
    card: ObjectId,
    payment: Payment,
    ability: Option<usize>,
    x: u32,
}

impl PlotBuilder {
    pub fn payment(mut self, payment: Payment) -> Self {
        self.payment = payment;
        self
    }
    /// Which of the card's plot abilities is used (see `GameAction::Plot`).
    pub fn ability(mut self, ability: usize) -> Self {
        self.ability = Some(ability);
        self
    }
    /// The value of X in the plot cost (rule 107.3d).
    pub fn x(mut self, x: u32) -> Self {
        self.x = x;
        self
    }
    pub fn build(self) -> GameAction {
        GameAction::Plot {
            player: self.player,
            card: self.card,
            payment: self.payment,
            ability: self.ability,
            x: self.x,
        }
    }
}

impl From<PlotBuilder> for GameAction {
    fn from(b: PlotBuilder) -> Self {
        b.build()
    }
}

/// Builds a `GameAction::Suspend`; see `GameAction::suspend`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "call .build() to get the GameAction"]
pub struct SuspendBuilder {
    player: PlayerId,
    card: ObjectId,
    payment: Payment,
    x: u32,
}

impl SuspendBuilder {
    pub fn payment(mut self, payment: Payment) -> Self {
        self.payment = payment;
        self
    }
    /// The value of X in "Suspend X—[cost]" (rule 107.3).
    pub fn x(mut self, x: u32) -> Self {
        self.x = x;
        self
    }
    pub fn build(self) -> GameAction {
        GameAction::Suspend {
            player: self.player,
            card: self.card,
            payment: self.payment,
            x: self.x,
        }
    }
}

impl From<SuspendBuilder> for GameAction {
    fn from(b: SuspendBuilder) -> Self {
        b.build()
    }
}

/// Builds a `GameAction::TurnFaceUp`; see `GameAction::turn_face_up`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "call .build() to get the GameAction"]
pub struct TurnFaceUpBuilder {
    player: PlayerId,
    permanent: ObjectId,
    payment: Payment,
    x: u32,
}

impl TurnFaceUpBuilder {
    pub fn payment(mut self, payment: Payment) -> Self {
        self.payment = payment;
        self
    }
    /// The value chosen for an X in the cost (rule 702.168e).
    pub fn x(mut self, x: u32) -> Self {
        self.x = x;
        self
    }
    pub fn build(self) -> GameAction {
        GameAction::TurnFaceUp {
            player: self.player,
            permanent: self.permanent,
            payment: self.payment,
            x: self.x,
        }
    }
}

impl From<TurnFaceUpBuilder> for GameAction {
    fn from(b: TurnFaceUpBuilder) -> Self {
        b.build()
    }
}

/// Builds a `GameAction::ActivateAbility`; see `GameAction::activate`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "call .build() to get the GameAction"]
pub struct ActivateAbilityBuilder {
    player: PlayerId,
    source: ObjectId,
    ability: usize,
    targets: Vec<Target>,
    payment: Payment,
    mana_choice: Option<ManaType>,
    x: u32,
    mode: Option<usize>,
}

impl ActivateAbilityBuilder {
    pub fn targets(mut self, targets: Vec<Target>) -> Self {
        self.targets = targets;
        self
    }
    pub fn payment(mut self, payment: Payment) -> Self {
        self.payment = payment;
        self
    }
    /// Which mana a mana ability adds (a `ManaType` or an
    /// `Option<ManaType>`).
    pub fn mana_choice(mut self, mana: impl Into<Option<ManaType>>) -> Self {
        self.mana_choice = mana.into();
        self
    }
    pub fn x(mut self, x: u32) -> Self {
        self.x = x;
        self
    }
    /// The mode of a modal activated ability (rule 700.2a).
    pub fn mode(mut self, mode: usize) -> Self {
        self.mode = Some(mode);
        self
    }
    pub fn build(self) -> GameAction {
        GameAction::ActivateAbility {
            player: self.player,
            source: self.source,
            ability: self.ability,
            targets: self.targets,
            payment: self.payment,
            mana_choice: self.mana_choice,
            x: self.x,
            mode: self.mode,
        }
    }
}

impl From<ActivateAbilityBuilder> for GameAction {
    fn from(b: ActivateAbilityBuilder) -> Self {
        b.build()
    }
}

/// Builds a `GameAction::DeclareAttackers`; see
/// `GameAction::declare_attackers`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "call .build() to get the GameAction"]
pub struct DeclareAttackersBuilder {
    player: PlayerId,
    attackers: Vec<AttackDeclaration>,
    payment: Payment,
    enlist: Vec<EnlistDeclaration>,
    exert: Vec<ObjectId>,
    bands: Vec<Vec<ObjectId>>,
}

impl DeclareAttackersBuilder {
    pub fn payment(mut self, payment: Payment) -> Self {
        self.payment = payment;
        self
    }
    /// Rule 702.154a: `attacker` enlists `creature` (once per call; call
    /// again for another instance of enlist, 702.154d).
    pub fn enlist(mut self, attacker: ObjectId, creature: ObjectId) -> Self {
        self.enlist.push(EnlistDeclaration { attacker, creature });
        self
    }
    /// Rules 701.43d / 508.1g: `attacker` is exerted as it attacks.
    pub fn exert(mut self, attacker: ObjectId) -> Self {
        self.exert.push(attacker);
        self
    }
    /// Rules 508.1e / 702.22c: `creatures` attack as a band (once per call;
    /// call again for another band).
    pub fn band(mut self, creatures: &[ObjectId]) -> Self {
        self.bands.push(creatures.to_vec());
        self
    }
    pub fn build(self) -> GameAction {
        GameAction::DeclareAttackers {
            player: self.player,
            attackers: self.attackers,
            payment: self.payment,
            enlist: self.enlist,
            exert: self.exert,
            bands: self.bands,
        }
    }
}

impl From<DeclareAttackersBuilder> for GameAction {
    fn from(b: DeclareAttackersBuilder) -> Self {
        b.build()
    }
}

/// Builds a `GameAction::DeclareBlockers`; see
/// `GameAction::declare_blockers`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "call .build() to get the GameAction"]
pub struct DeclareBlockersBuilder {
    player: PlayerId,
    blockers: Vec<BlockDeclaration>,
    payment: Payment,
}

impl DeclareBlockersBuilder {
    pub fn payment(mut self, payment: Payment) -> Self {
        self.payment = payment;
        self
    }
    pub fn build(self) -> GameAction {
        GameAction::DeclareBlockers {
            player: self.player,
            blockers: self.blockers,
            payment: self.payment,
        }
    }
}

impl From<DeclareBlockersBuilder> for GameAction {
    fn from(b: DeclareBlockersBuilder) -> Self {
        b.build()
    }
}
