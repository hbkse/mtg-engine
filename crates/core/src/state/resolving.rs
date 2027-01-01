//! What a resolving spell or ability keeps from one instruction to the next (rule 608).

use super::{CreatedBy, is_zero_u32};
use crate::effect::Effect;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaType;
use crate::target::Target;
use serde::{Deserialize, Serialize};

/// The spell or ability whose instructions are being followed (rule
/// 608.2), while they are (`GameState::resolving`), or the one whose
/// instructions ask the pending decision (`GameState::asked_by`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Resolving {
    /// Its controller (rule 603.2: what caused an event).
    pub controller: PlayerId,
    /// The spell, or the ability's source.
    pub source: ObjectId,
    /// It's a spell, not an ability (rule 112.1).
    pub spell: bool,
    /// It's a triggered ability (rule 603), delayed and reflexive ones
    /// included.
    pub triggered: bool,
    /// Rule 115.1: its targets as they were chosen: off the stack while it
    /// resolves (608.1), it still targets them.
    pub targets: Vec<Target>,
    /// The ability's oracle text (`StackEntry::text`), for what it creates
    /// (`EffectOrigin::text`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// What created the ability (`StackEntry::created_by`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Box<CreatedBy>>,
    /// Which of the source's abilities it is (`ResolutionContext::
    /// ability_index`): what kind of ability causes an event (702.29a).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ability_index: Option<usize>,
    /// The keyword it's a triggered ability of (`Condition::
    /// ResolvingTriggeredAbilityOf`), where a card asks for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triggered_keyword: Option<crate::ability::KeywordAbility>,
}

/// The largest number a player may choose where the rules set no limit (rule
/// 107.1): far beyond any number that matters in a game, and small enough
/// for the engine to add to and subtract from a life total.
pub const LARGEST_NUMBER: u32 = 1_000_000_000;

/// What an object is chosen for (`EffectChoice::ChooseObjects`), when the
/// question says so.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum ChosenFor {
    #[default]
    Nothing,
    /// To be the player's Ring-bearer (rule 701.54a).
    RingBearer,
    /// `voter`'s vote (rule 701.38a); `secretly`: a client keeps the answer
    /// from the other players.
    Vote { voter: PlayerId, secretly: bool },
    /// Only the chooser sees the choice until every player has made theirs
    /// (`Effect::SecretlyChooseObjects`): a client keeps the answer from
    /// the other players.
    Secretly,
    /// To be put into its owner's graveyard by a state-based action, where
    /// what happens instead of a player losing the game at the same time
    /// would move it elsewhere (rule 704.3).
    Graveyard,
}

impl ChosenFor {
    pub(super) fn is_nothing(&self) -> bool {
        *self == ChosenFor::Nothing
    }
}

/// A number a player chose secretly (`ResolutionContext::secret_numbers`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SecretNumber {
    pub player: PlayerId,
    pub number: u32,
    /// Every player sees it (rule 701.20a): all of them have chosen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub revealed: bool,
}

/// Rule 101.4: the choices of an instruction that has each player choose
/// and then act ("each player sacrifices", "each player discards") made so
/// far, in APNAP order; the chosen objects are acted on together once
/// every player has chosen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SimultaneousBatch {
    /// What each player does with what they chose (sacrifice, in saves
    /// from before discards were gathered too).
    #[serde(default)]
    pub action: SimultaneousAction,
    /// How many players still choose.
    pub players_left: u32,
    /// Each object chosen so far, with the player acting on it.
    pub chosen: Vec<(PlayerId, ObjectId)>,
    /// Discards only: the chosen cards their owner puts on top of their
    /// library instead (rule 614.1a, "you may put it on top of your library
    /// instead").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub to_library: Vec<ObjectId>,
}

/// The action a [`SimultaneousBatch`] gathers choices for.
#[derive(
    Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema,
)]
pub enum SimultaneousAction {
    /// Rule 701.21a: each player sacrifices the permanents they chose.
    #[default]
    Sacrifice,
    /// Rule 701.9a: each player discards the cards they chose (or that were
    /// picked at random, 701.9b).
    Discard,
}

/// What the event a triggered ability triggered on was about (rules 603.2,
/// 608.2k), by the names its words use: "it" / "that creature", "that
/// player", and the other object. A replacement effect's, and those of the
/// additional effect of a prevention or regeneration (614.1a, 615.5): the
/// event it applied to.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema,
)]
pub struct Roles {
    /// "It": `Objects::Triggering`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object: Option<Target>,
    /// "That player": `PlayerRef::Triggering`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player: Option<PlayerId>,
    /// `Objects::TriggeringOther`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other: Option<Target>,
}

impl Roles {
    /// Those of an event about one object or player.
    pub(crate) fn about(object: Target) -> Roles {
        Roles {
            object: Some(object),
            ..Roles::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        *self == Roles::default()
    }

    /// Whether one of them is `t`.
    pub(crate) fn names(&self, t: &Target) -> bool {
        self.object.as_ref() == Some(t) || self.other.as_ref() == Some(t)
    }

    /// `old` became `new` (rules 400.7a-c, 603.7g).
    pub(crate) fn replace(&mut self, old: ObjectId, new: ObjectId) {
        for t in [&mut self.object, &mut self.other].into_iter().flatten() {
            if *t == Target::Object(old) {
                *t = Target::Object(new);
            }
        }
    }

    /// These, each one missing taken from `outer`: a delayed or reflexive
    /// trigger's event, then that of the ability that created it (603.7c).
    pub(crate) fn or(self, outer: Roles) -> Roles {
        Roles {
            object: self.object.or(outer.object),
            player: self.player.or(outer.player),
            other: self.other.or(outer.other),
        }
    }
}

/// What an instruction did, under the name a card gives it (`Effect::named`).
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
pub struct Outcome {
    /// What it moved or created, else chose, dealt damage to or tapped, as
    /// the objects they became (rule 400.7j); else what it put counters on,
    /// listed once for each counter (`Amount::Listings`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub objects: Vec<ObjectId>,
    /// "That many", "that much".
    #[serde(default)]
    pub count: i32,
    /// The excess damage it dealt (rule 120.4b).
    #[serde(default)]
    pub excess: i32,
    /// Whether `objects` moved: a permanent among them is read as it last
    /// existed on the battlefield (rule 608.2h).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub moved: bool,
}

impl Outcome {
    /// This and what another instruction did.
    pub(crate) fn join(&mut self, other: Outcome) {
        for id in other.objects {
            if !self.objects.contains(&id) {
                self.objects.push(id);
            }
        }
        self.count += other.count;
        self.excess += other.excess;
        self.moved |= other.moved;
    }

    pub(crate) fn of(objects: Vec<ObjectId>) -> Outcome {
        Outcome {
            count: objects.len() as i32,
            objects,
            ..Outcome::default()
        }
    }
}

/// Everything an effect needs to know about the spell or ability it is part
/// of; kept while resolution is paused for a choice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
// Already about its own resolution.
#[derive(mtg_engine_derive::Walk)]
#[walk(skip)]
pub struct ResolutionContext {
    /// Rule 706.3c: the die roll being followed, for "roll again".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rolling: Option<Box<crate::mechanics::dice::DieRoll>>,
    /// Rule 201.5a: for an ability another object granted, that object.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granted_by: Option<ObjectId>,
    pub controller: PlayerId,
    pub source: ObjectId,
    /// What an object's own static ability does to it is being worked out:
    /// the source is that object as it is, not the permanent it was before
    /// (rule 400.7). Never so while a resolution is paused.
    #[serde(skip)]
    pub source_as_it_is: bool,
    /// Chosen targets; `None` where the target became illegal (608.2b).
    pub targets: Vec<Option<Target>>,
    pub x: u32,
    pub kicked: u32,
    pub mana_choice: Option<ManaType>,
    /// A number carried by a triggering event (`Amount::EventAmount`).
    pub event_amount: i32,
    /// The excess damage in the triggering event
    /// (`Amount::EventExcessDamage`).
    pub event_excess: i32,
    /// The mana the triggering event spent (rules 603.2, 702.24a: "whenever
    /// its cumulative upkeep is paid, ... for each {B} or {R} spent this
    /// way"; `Amount::EventManaSpent`), or produced (106.12a: "whenever
    /// [a land] is tapped for mana"; `SourceRelation::ColorOfEventMana`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub event_mana: Vec<crate::mana::ManaType>,
    /// Rule 701.38: the votes cast while this resolves (`Effect::Vote`), or
    /// those the triggering event was about.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub votes: Vec<crate::mechanics::vote::Vote>,
    /// The counters the triggering events put on what it's about, by kind
    /// (rules 122.6, 603.2c: "the same number and kind of counters",
    /// `Effect::PutThoseCounters`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub event_counters: Vec<(crate::object::CounterKind, u32)>,
    /// Rules 615.5 / 615.12: the damage a prevention effect actually
    /// prevented, for its additional effect (`Amount::PreventedThisWay`).
    #[serde(default, skip_serializing_if = "crate::event::is_zero_i32")]
    pub prevented: i32,
    /// The most recent permanent sacrificed by this spell/ability (as a cost
    /// or effect), as the card now in the graveyard.
    pub last_sacrificed: Option<ObjectId>,
    /// The objects that paid this spell's or ability's cost (sacrificed,
    /// exiled, ...), as the objects they became (rule 400.7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paid_for_cost: Vec<ObjectId>,
    /// Excess damage dealt by the last damage instruction (rule 120.4b).
    pub last_excess: i32,
    /// What each instruction named so far did (`Effect::named`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub known: Vec<(crate::name::Name, Outcome)>,
    /// The objects the previous instruction moved or created, as the
    /// objects they became (rule 400.7j).
    pub last_moved: Vec<ObjectId>,
    /// The objects the previous `ChooseObjects` chose.
    pub last_chosen: Vec<ObjectId>,
    /// Rule 608.2c: the objects `Effect::TrackObjects` named in this
    /// resolution (`Objects::Tracked`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tracked: Vec<ObjectId>,
    /// Rules 603.10a / 115.7: what the spell or ability that triggered this
    /// ability targeted when it triggered (`StackEntry::triggering_targets`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triggering_targets: Option<crate::stack::RecordedTargets>,
    /// Rule 701.26a: the permanents the last `Effect::Tap` tapped ("tapped
    /// this way").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub last_tapped: Vec<ObjectId>,
    /// Rule 608.2c: what the last `Effect::PutCounters` put counters on,
    /// each listed once for each of them ("for each +1/+1 counter you put
    /// on a creature this way").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub last_put_on: Vec<ObjectId>,
    /// Rule 707.2: each token this resolution created as a copy
    /// (`Effect::CreateTokenCopies`), with what it was created as a copy of
    /// (`Objects::CopiedBy`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub copied: Vec<(ObjectId, ObjectId)>,
    /// Rule 120.3: the permanents the last damage instruction dealt
    /// damage to ("if a Dragon is dealt damage this way"): only damage
    /// actually dealt (none that was prevented, 615.6), to whatever
    /// permanent it was dealt to (a redirection's, 614.9).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub last_damaged: Vec<ObjectId>,
    /// Rule 701.20a: the objects the previous `Effect::Reveal` revealed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub last_revealed: Vec<ObjectId>,
    /// What the previous instruction did, as a number (`Amount::LastCount`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_count: Option<i32>,
    /// How many times the object being affected was listed as a target
    /// (`Amount::Listings`, divided effects).
    pub listings: i32,
    /// The object a static ability's effect is being applied to, while its
    /// amount is computed for it (`Objects::Affected`, rules 611.3a,
    /// 613.4c).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affected: Option<ObjectId>,
    /// "That player" bound by `Effect::ForEachPlayer`.
    pub that_player: Option<PlayerId>,
    /// What the event a triggered ability triggered on was about.
    #[serde(default, skip_serializing_if = "Roles::is_empty")]
    pub roles: Roles,
    /// Which ability of the source is resolving (activated/triggered).
    pub ability_index: Option<usize>,
    /// Which one, whatever other abilities the source gains or loses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ability_identity: Option<crate::object::AbilityIdentity>,
    /// The keyword the resolving ability is a triggered ability of
    /// (`mechanics::triggered_keyword`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triggered_keyword: Option<crate::ability::KeywordAbility>,
    /// Rule 700.2d: while one of several chosen modes resolves, `targets`
    /// are that mode's and these are the spell's full list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub all_targets: Option<Vec<Option<Target>>>,
    /// Rule 115.1: the spell's or ability's targets as they were chosen
    /// (`Target::Unchosen` for one left unchosen), legal or not, for what
    /// it targets while it resolves ("a spell that targets only a single
    /// creature").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chosen_targets: Vec<Target>,
    /// Rule 106.12: this is a mana ability with {T} in its cost resolving
    /// ("tapped for mana").
    #[serde(default)]
    pub tapped_for_mana: bool,
    /// The types of mana produced so far (by this mana ability, or, for a
    /// triggered mana ability, by the one that triggered it).
    #[serde(default)]
    pub mana_produced: Vec<ManaType>,
    /// The types of mana spent on the ability's activation cost.
    #[serde(default)]
    pub mana_spent: Vec<ManaType>,
    /// Rule 107.4h: the types of the snow mana among it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_spent_snow: Vec<ManaType>,
    /// Rule 118.12: the types of mana the last cost paid while this
    /// resolves spent ("for each {B} or {R} spent this way").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_paid: Vec<ManaType>,
    /// Rule 106.13: the unspent mana the last `Effect::LoseUnspentMana` made
    /// players lose.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_lost: Vec<crate::mana::ManaUnit>,
    /// Rule 705.2: the players whose coin came up tails in the last
    /// `Effect::EachFlipsCoin` (`PlayerRef::CoinCameUpTails`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub coin_tails: Vec<PlayerId>,
    /// Rule 608.2e: the players who chose to do what the last
    /// `Effect::EachPlayerMay` offered (`PlayerRef::EachWhoDoes`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub who_do: Vec<PlayerId>,
    /// Rule 608.2d: the players chosen as friends, and as foes, by the last
    /// `Effect::ChooseFriendOrFoe` (`PlayerRef::EachFriend`, `EachFoe`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub friends: Vec<PlayerId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub foes: Vec<PlayerId>,
    /// The coins flipped twice whose result is settled, for the instruction
    /// flipping them (`Effect::KeepCoin`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settled_coins: Vec<bool>,
    /// The flips `Effect::FlipCoinsUntilLost` has won so far.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub flips_won: u32,
    /// Rules 602.2b / 106.3: where that mana came from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_spent_sources: Vec<crate::object::ManaSpentFrom>,
    /// How many entries at the end of `targets` are those of the spell or
    /// ability that created this delayed or reflexive trigger, following its
    /// own without being its targets (rule 115.10a).
    #[serde(default)]
    pub ride_along: usize,
    /// Rule 700.2d: while one of several chosen modes resolves, where its
    /// targets start in `chosen_targets` (`all_targets` holds the rest).
    #[serde(default, skip_serializing_if = "crate::event::is_zero_usize")]
    pub target_window_start: usize,
    /// Rules 601.2c / 115.3: which instance of the word "target" each of
    /// `chosen_targets` is for (`Objects::TargetsOfInstance`), where the
    /// text has several.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_instances: Vec<usize>,
    /// Rule 605.3b: a mana ability (or a replacement's effect) resolving
    /// at once: the type of its mana was chosen as it was activated.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub immediate: bool,
    /// Rules 106.1a / 605.3b: the colors an "any combination of colors"
    /// mana ability adds, chosen as it was activated
    /// (`AdditionalCost::ManaCombination`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mana_combination: Vec<ManaType>,
    /// Rules 106.12b / 605.3b: the type its player chose for a replacement
    /// effect ("it produces mana of a color of your choice instead"), apart
    /// from the ability's own choice (`mana_choice`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaced_mana_choice: Option<ManaType>,
    /// Rules 605.3a / 106.4: the player a mana ability's controller chose
    /// for "choose a player. That player adds ..." as it was activated
    /// (`AdditionalCost::ManaAbilityPlayer`; `PlayerRef::ChosenForManaAbility`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mana_player: Option<PlayerId>,
    /// Rule 605.3b: resolving a mana ability, the objects named with its
    /// activation for its choice (`AdditionalCost::ManaAbilityChoice`),
    /// which its `Effect::ChooseObjects` takes instead of asking.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mana_chosen: Option<Vec<ObjectId>>,
    /// Rule 701.27g: for an ability of a permanent, how many times the
    /// permanent had transformed when the ability was put on the stack (a
    /// delayed trigger: when it was created); `None` for a spell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_transformations: Option<u32>,
    /// Rule 608.2d: the player making the choices of the effect being
    /// followed (`Effect::ChosenBy`), when it isn't the usual one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chooser: Option<PlayerId>,
    /// Rule 608.2c: the player performing the instructions being followed
    /// (`Effect::PerformedBy`), when it isn't the controller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performer: Option<PlayerId>,
    /// Rule 608.2c: the players performing the instructions being followed
    /// together, each their own part ("each player returns ..."), when
    /// `Effect::PerformedBy` names several.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub performers: Vec<PlayerId>,
    /// Rule 614.5: while a replacement effect's own instructions are
    /// followed (a draw replaced by "[effect] instead"), the replacement
    /// effects already applied to the event they replace: none of them
    /// applies again to the draws those instructions make.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applied_replacements: Vec<crate::engine::replacement::EffectId>,

    /// Rule 101.4: while "each player sacrifices" or "each player
    /// discards" is followed, the players still to choose and the objects
    /// chosen so far, all acted on at once after the last player chooses.
    #[serde(
        default,
        alias = "sacrifice_batch",
        skip_serializing_if = "Option::is_none"
    )]
    pub simultaneous: Option<SimultaneousBatch>,
    /// Rule 120.1: while a damage instruction's sources each deal their
    /// damage, the one dealing it now (`Objects::DamageSource`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub damage_source: Option<ObjectId>,
    /// Rules 608.2d / 607.2d: the creature type chosen while this resolves
    /// ("choose a creature type"), kept here as well as on the source, which
    /// may have left (an emblem it creates refers to it, 114.4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_creature_type: Option<String>,
    /// Rules 608.2d / 101.4: every creature type chosen while this resolves
    /// ("each player chooses a creature type"), for "of a type chosen this
    /// way".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types_chosen: Vec<String>,
    /// The card name chosen while this resolves, likewise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_name: Option<String>,
    /// Rule 608.2d: each card name chosen while this resolves, by who
    /// chose it ("each player chooses a card name"), for "the name that
    /// player chose".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chosen_names: Vec<(PlayerId, String)>,
    /// The color chosen while this resolves, likewise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_color: Option<crate::mana::Color>,
    /// Rules 608.2d / 105.3: the colors chosen while this resolves ("the
    /// color or colors of your choice", `Effect::ChooseColors`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chosen_colors: Vec<crate::mana::Color>,
    /// Rules 608.2d / 607.2d: the number chosen while this resolves
    /// (`Effect::ChooseNumber`), which `Amount::ChosenNumber` reads before
    /// the source's (608.2h: also once the source is gone).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_number: Option<u32>,
    /// Rules 608.2d / 101.4: the number each player chose secretly while
    /// this resolves (`Effect::SecretlyChooseNumbers`), "the number that
    /// player chose".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub secret_numbers: Vec<SecretNumber>,
    /// Rule 608.2d: the number a player guessed one of them is
    /// (`NumberGuess`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guessed_number: Option<u32>,
    /// Rule 400.7h: the spells cast while this resolved, as the effect
    /// allowed (`Objects::CastThisWay`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cast_this_way: Vec<ObjectId>,
    /// Rule 608.2g: the player about to search their library was offered
    /// the cards that may be cast while searching it; the search then finds
    /// this in place of `last_chosen`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast_before_searching: Option<Vec<ObjectId>>,
    /// Whether a spell is resolving (rule 608.2), not an ability: "can't be
    /// countered by [filter] spells" (101.2) asks.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub spell: bool,
    /// Whether a triggered ability is resolving (rule 603), delayed and
    /// reflexive ones included: "triggered abilities you control can't cause
    /// you to ..." (101.2) asks.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub triggered: bool,
    /// Rule 608.2h: the spells and abilities this spell or ability
    /// countered, as their stack entries last were ("copy the spell
    /// countered this way", "if an ability of a creature is countered this
    /// way").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub countered: Vec<crate::stack::StackEntry>,
    /// Rule 608.2c: where in this turn's events the resolution began
    /// (`Window::ThisResolution`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub events_from: Option<u32>,
    /// Rule 608.2c: where in this turn's events the current pass of a
    /// repeated process began (`Window::ThisProcess`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process_from: Option<u32>,
    /// Rule 608.2c: the process `Effect::RepeatProcess` repeats.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process: Option<Box<Effect>>,
    /// Rule 400.7: for an ability, "this" as it was found when the ability
    /// was put on the stack (`StackEntry::source_found`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub this_found: Option<ObjectId>,
    /// The resolving ability's oracle text (`StackEntry::text`), for the
    /// words a choice it asks is described in ("you may search your
    /// library ..."); `None` for a spell or an ability without text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// What created the resolving ability (`StackEntry::created_by`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Box<CreatedBy>>,
}

/// Rule 118.9: an alternative cost a static ability allows for a particular
/// spell (`StaticAbility::SpellAlternativeCost`,
/// `GameState::spell_alternative_costs`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllowedCost {
    /// The permanent whose ability allows it (`None`: an effect that applies
    /// to the player's next spell, 611.2f).
    pub by: Option<ObjectId>,
    pub mana: crate::mana::ManaCost,
    /// Its parts that aren't mana.
    pub other: Vec<crate::ability::Cost>,
    /// Rule 601.3c: cast for it, the spell may be cast as though it had
    /// flash.
    pub as_though_flash: bool,
}

/// Rule 601.3: `player` plays `card` by the permission of `source`, which
/// they named among several (`GameState::playing_by`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayingBy {
    pub player: PlayerId,
    pub card: ObjectId,
    pub source: ObjectId,
}

/// Rules 601.2a / 601.2g-h: a card whose costs are being paid
/// (`GameState::paid_for`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaidFor {
    pub card: ObjectId,
    /// It's being cast from the top of a library: what lets its caster "cast
    /// spells from the top of your library" goes on speaking of it.
    pub top_of_library: bool,
}

/// A resolution that stopped for a player's choice (rule 608.2d) and will
/// continue with `remaining` once the choice is made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PausedResolution {
    pub ctx: ResolutionContext,
    pub remaining: Vec<Effect>,
}
