//! The complete state of a game. `GameState` is a plain value: clone it,
//! serialize it, diff it. It is only ever changed by [`crate::apply`].
//!
//! Rules embodied here (see the engine modules for the process rules):
//! - 100.1 / 100.2: a game of two or more players, each with a deck; 102.2:
//!   in a two-player game the opponent is the other player (`opponents`);
//!   101.4: APNAP order (`apnap_order`).
//! - 103.1: the starting player is chosen at random; 103.3: decks are
//!   shuffled and become libraries (`GameState::new`).
//! - 109.3 / 110.3 / 613.1: current characteristics start from the printed
//!   card and apply counters and continuous effects (`power`, `toughness`,
//!   `has_keyword`); 302.4 / 302.4c: power and toughness are computed from the
//!   printed values plus modifications (every layer: `layers`); 611.3 / 611.3a-b: effects from static abilities apply to whatever
//!   matches at any given moment, only while the source is on the battlefield;
//!   611.2c: effects from resolved spells are locked to the objects they
//!   affected (`ContinuousEffect::affected`); 613.7 / 613.7b: continuous effects
//!   carry timestamps.
//! - 208.5: a creature with no printed power has none here (`None`), which
//!   callers treat as 0.
//! - 109.4b: a trigger waiting to go on the stack already has a controller
//!   (`PendingTrigger::controller`).
//! - 400.7: moving zones makes a new object, so ids are reassigned
//!   (`new_object`).

use crate::ability::{
    Ability, AsksStatic, CausedAction, Causes, Cost, Keyword, ProposedEvent, Restriction,
    StaticAbility, Who,
};
use crate::card::{CardDefinition, OracleId};
use crate::effect::{Amount, CardDestination, Effect, RestDestination};
use crate::engine::asker::{Asker, ChosenTargets};
use crate::engine::targets;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaCost, ManaType};
use crate::object::GameObject;
use crate::player::Player;
use crate::rng::Rng;
use crate::stack::{StackEntry, TargetedBy};
use crate::target::Target;
use crate::target::TargetSpec;
use crate::turn::{Step, TurnState};
use crate::zone::Zone;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum GameStatus {
    /// Rule 103.5: players are deciding on their opening hands.
    Mulligans,
    InProgress,
    /// Rule 104: `winner` is `None` for a draw.
    Finished {
        winner: Option<PlayerId>,
    },
}

/// Something the engine needs a player to decide before the game can go on.
/// While a decision is pending, only the matching action from that player is
/// accepted (plus `Concede`).
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum Decision {
    /// Answer with `KeepHand` or `Mulligan`.
    Mulligan { player: PlayerId },
    /// Rule 103.5: answer with `ChooseObjects` naming `count` cards in hand.
    PutOnBottom { player: PlayerId, count: usize },
    /// Answer with `DeclareAttackers`.
    DeclareAttackers { player: PlayerId },
    /// Rule 508.1a as an effect changes it ("you choose which creatures
    /// attack": `StaticAbility::ChoosesOpponentsAttackers`): choose which of
    /// `candidates` attack for `attacking`, who then declares them, choosing
    /// what each attacks. Answer with `ChooseObjects`.
    ChooseAttackers {
        player: PlayerId,
        attacking: PlayerId,
        candidates: Vec<ObjectId>,
    },
    /// Answer with `DeclareBlockers` (rule 509.1). Built with
    /// `Decision::declare_blockers`.
    DeclareBlockers {
        player: PlayerId,
        /// Rule 509.1 as an effect changes it ("you choose how those
        /// creatures block"): `player` declares the blockers of this
        /// defending player, whose creatures block; `None`: `player`'s own.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        defending: Option<PlayerId>,
        /// Rules 509.1d-f: blocks another player chose for `player`'s
        /// creatures that have a cost to block, which is `player`'s to pay
        /// or refuse: answer with `DeclareBlockers` naming exactly these
        /// and a payment for the cost, or with no blockers to refuse (the
        /// other player then chooses the blocks again).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        proposed: Vec<crate::action::BlockDeclaration>,
    },
    /// "Instead of declaring blockers, choose any number of creatures and
    /// divide them into piles, one for each attacker, assigned at random"
    /// (`StaticAbility::BlockersInRandomPiles`): answer with
    /// `DeclareBlockers` naming, for each creature chosen, one of
    /// `attackers` to stand for its pile; which attacker each pile then
    /// blocks is random.
    DivideBlockers {
        player: PlayerId,
        attackers: Vec<ObjectId>,
    },
    /// Rules 510.1c / 702.19b: divide `attacker`'s `amount` combat damage
    /// among the creatures blocking it, each listed with the damage that's
    /// lethal to it (702.19b, 702.2c), and, with trample, what it's
    /// attacking (`trample_to`) once every blocker is assigned lethal damage.
    /// Asked only when there is more than one way to assign it. Answer with
    /// `AssignCombatDamage`. Rule 510.1d: a blocker blocking several
    /// attackers divides its damage the same way: then `attacker` is that
    /// blocker and `blockers` are the attackers it blocks. `player` is its
    /// controller, unless an effect or banding (702.22j-k) has the other
    /// player assign it.
    ///
    /// (Field names follow the attacking case.)
    AssignCombatDamage {
        player: PlayerId,
        attacker: ObjectId,
        amount: u32,
        blockers: Vec<(ObjectId, u32)>,
        trample_to: Option<Target>,
        /// "You may have this creature assign its combat damage as though
        /// it weren't blocked" (an exception to rule 510.1c): what it's
        /// attacking; assigning all `amount` to it is then also legal.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        as_though_unblocked: Option<Target>,
        /// "You may assign this creature's combat damage divided as you
        /// choose among defending player and/or any number of creatures
        /// they control" (an exception to rules 510.1b-c): that player and
        /// those creatures; any division of `amount` among them is then
        /// also legal. When it isn't blocked (or its controller is to use
        /// such a way), `trample_to` is what it assigns its damage to
        /// otherwise.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        divided_among: Vec<Target>,
        /// "If this creature is unblocked, you may have it assign its combat
        /// damage to a creature defending player controls" (an exception to
        /// rule 510.1b): `divided_among` is those creatures, and all
        /// `amount` goes to one of them, or to `trample_to`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        undivided: bool,
        /// Trample over planeswalkers (rule 702.19c), attacking a
        /// planeswalker: once `trample_to`, the planeswalker, is assigned
        /// this much damage, the rest may go to this player, its
        /// controller.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        over_planeswalker: Option<(u32, Target)>,
    },
    /// Rule 514.1: answer with `ChooseObjects` naming `count` cards in hand.
    Discard { player: PlayerId, count: usize },
    /// Rule 704.5j: answer with `ChooseObjects` naming the one to keep. Asked
    /// before anything else the same check of state-based actions does: it
    /// all happens at once, after the answer (704.3).
    LegendRule {
        player: PlayerId,
        name: String,
        candidates: Vec<ObjectId>,
        /// The permanents such choices already made in this check will put
        /// into graveyards.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        leaving: Vec<ObjectId>,
    },
    /// Rule 608.2d: a choice made while a spell or ability resolves. Answer
    /// with `ChooseObjects` (cards/permanents) or `ChooseOption` (yes/no).
    EffectChoice {
        player: PlayerId,
        choice: EffectChoice,
    },
    /// Rule 603.3d: choose targets for a triggered ability being put on the
    /// stack. Answer with `ChooseTargets`.
    TriggerTargets {
        player: PlayerId,
        source_name: String,
        specs: Vec<TargetSpec>,
        /// Rules 700.2e / 601.2c: `player` is casting this spell, whose mode
        /// another player has just chosen, and names that mode's targets.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spell: Option<ObjectId>,
    },
    /// Rules 700.2 / 700.2b: the controller of a modal triggered ability
    /// chooses the mode as it is put on the stack (603.3c). Answer with
    /// `ChooseOption`.
    TriggerMode {
        player: PlayerId,
        source_name: String,
        /// Modes that may be chosen (others were already used, or are
        /// otherwise unavailable).
        available: Vec<usize>,
        /// "Choose up to ..." (rule 700.2b): the option that chooses no
        /// (more) modes, if that's allowed.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        choose_none: Option<usize>,
    },
    /// Rule 614.12a: "as this enters, choose a ...". Answer a creature type
    /// or card name with `ChooseName`, a color with `ChooseOption` (an index
    /// into `Color::ALL`). `looked` is an opponent's hand when the ability
    /// says to look at one first.
    EnterChoice {
        player: PlayerId,
        object: ObjectId,
        kind: crate::ability::EnterChoiceKind,
        looked: Vec<ObjectId>,
        /// The names that may be answered, when the choice is among a list
        /// (a card type, a basic land type, or the types an ability lists);
        /// empty when any name of the kind may be.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        options: Vec<String>,
    },
    /// Rules 614.1c / 707.5: "you may have this enter as a copy of ...":
    /// answer with `ChooseObjects` naming one of `candidates`, or none to
    /// decline.
    EnterAsCopy {
        player: PlayerId,
        object: ObjectId,
        candidates: Vec<ObjectId>,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Rules 614.10 / 614.10b: `player` may skip `step` (which is about to
    /// begin) because of `source`'s ability: answer `ChooseOption` 1 to
    /// skip it, 0 not to.
    MaySkipStep {
        player: PlayerId,
        step: crate::turn::Step,
        source: ObjectId,
    },
    /// Rule 502.3: the active player determines which permanents they
    /// control untap, as effects give them a choice ("you may choose not to
    /// untap", "can't untap more than N", "can untap only permanents of the
    /// chosen type"); rule 502.4: nobody has priority meanwhile. Answer
    /// with `ChooseObjects` naming the permanents that untap, among
    /// `candidates` (the tapped ones that may): at most `max` of each
    /// limit's `among`; if `chosen_types` isn't empty, one type chosen from
    /// each of its lists, and only permanents with every chosen type; and
    /// every candidate that isn't `optional` (and has the chosen types)
    /// untaps unless a limit keeps it from doing so.
    UntapStep {
        player: PlayerId,
        candidates: Vec<ObjectId>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        optional: Vec<ObjectId>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        limits: Vec<UntapLimit>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        chosen_types: Vec<Vec<crate::card::CardType>>,
    },
    /// Rules 614.10 / 614.10b: `player`'s turn is about to begin, and
    /// `source`'s ability lets them skip it: answer `ChooseOption` 1 to
    /// skip it, 0 not to.
    MaySkipTurn { player: PlayerId, source: ObjectId },
    /// Rule 614.12a: "as this enters, choose a [object]": answer with
    /// `ChooseObjects` naming one of `candidates` (`count` different ones
    /// when it's more than 1). With `optional` ("you may"), naming none
    /// chooses nothing. With `any_number` (rule 107.1c: "any number of"),
    /// any number of different candidates, none included.
    EnterChooseObject {
        player: PlayerId,
        object: ObjectId,
        candidates: Vec<ObjectId>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
        #[serde(default = "one_play", skip_serializing_if = "is_one_play")]
        count: u32,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        any_number: bool,
        /// "As this becomes attached to a creature, choose a [object]"
        /// (rule 701.3a), not as it enters.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        becoming_attached: bool,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Rule 614.13: "as this enters, exile any number of ...": answer with
    /// `ChooseObjects` naming any of `candidates` (none included), at most
    /// `max` of them when it says "up to X".
    EnterExiling {
        player: PlayerId,
        object: ObjectId,
        candidates: Vec<ObjectId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<u32>,
        /// At least this many ("exile an instant or sorcery card"; never
        /// more than there are candidates, 609.3).
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        min: u32,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Rules 614.1c / 614.13 / 702.82a: "as this enters, sacrifice any
    /// number of [permanents]" and devour: answer with `ChooseObjects`
    /// naming any of `candidates` (none included).
    EnterSacrificing {
        player: PlayerId,
        object: ObjectId,
        candidates: Vec<ObjectId>,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Rule 702.38a: amplify: "as this enters, reveal any number of cards
    /// from your hand that share a creature type with it": answer with
    /// `ChooseObjects` naming any of `candidates` (none included).
    EnterRevealing {
        player: PlayerId,
        object: ObjectId,
        candidates: Vec<ObjectId>,
    },
    /// Rule 614.1a: "if this would enter, [sacrifice / you may discard]
    /// [something] instead. If you do, put it onto the battlefield. If you
    /// don't, put it into its owner's graveyard": answer with
    /// `ChooseObjects` naming `count` of `candidates`, or, with `optional`,
    /// none (it doesn't enter).
    EnterOnlyIf {
        player: PlayerId,
        object: ObjectId,
        action: crate::ability::EntryAction,
        candidates: Vec<ObjectId>,
        count: u32,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Rule 614.12a: choose one of `candidates` for an entering permanent:
    /// with `chosen_player`, its "chosen player" ("as this enters, choose a
    /// player / an opponent", 607.2d); with `protector`, the battle's
    /// protector (rules 310.9a / 310.12a: a Siege's among its controller's
    /// opponents, asked only when there are several); otherwise an opponent
    /// whose hand to look at. Answer with `ChooseOption` (an index into
    /// `candidates`).
    ChoosePlayer {
        player: PlayerId,
        candidates: Vec<PlayerId>,
        /// The entering permanent this choice is for.
        object: ObjectId,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        chosen_player: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        protector: bool,
    },
    /// Rule 303.4f: choose what an Aura entering the battlefield (other
    /// than by resolving as an Aura spell) will enchant, among the legal
    /// `candidates` (it doesn't target them). Answer with `ChooseObjects`
    /// naming exactly one.
    ChooseEnchanted {
        player: PlayerId,
        object: ObjectId,
        candidates: Vec<ObjectId>,
    },
    /// Rule 702.94a: `card`, which has miracle, was just drawn as `player`'s
    /// first card this turn: reveal it (`ChooseOption` 1), and its miracle
    /// trigger lets them cast it for `cost`, or don't (0). Asked as it's
    /// drawn, before the game goes on (a resolution that drew it continues
    /// afterwards).
    Miracle {
        player: PlayerId,
        card: ObjectId,
        cost: ManaCost,
        /// The cost of its other half or face, when each has its own ("its
        /// miracle cost is equal to its mana cost reduced by {4}" on a
        /// split card, rule 709.3a).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        other_cost: Option<ManaCost>,
    },
    /// Rule 121.9: `card` was just drawn as `player`'s first card this turn,
    /// and `source` lets them reveal it as they draw it: do (`ChooseOption`
    /// 1), or don't (0). Asked whatever the card is, so that the question
    /// tells the other players nothing.
    RevealDrawn {
        player: PlayerId,
        card: ObjectId,
        source: ObjectId,
    },
    /// Rule 700.2e: `caster` is casting `spell`, whose mode another player
    /// chooses as it's cast: `player` chooses one of `available` (the
    /// modes with which the cast is legal). Answer `ChooseOption`
    /// with the mode's index; the cast then goes on with that mode.
    ChooseSpellMode {
        player: PlayerId,
        caster: PlayerId,
        spell: ObjectId,
        available: Vec<usize>,
    },
    /// Rule 702.132a: `caster` is casting `spell`, which has assist, and
    /// chose `player`: they may activate mana abilities and pay for any
    /// amount up to `generic` of its generic mana. Answer `PayCost` with
    /// that amount as the payment's `times`, or no payment to pay nothing.
    Assist {
        player: PlayerId,
        caster: PlayerId,
        spell: ObjectId,
        generic: u32,
    },
    /// Rules 702.132a / 601.2g-h: `player` pays `mana`, what's left of the
    /// cost of the spell with assist they're casting after another player's
    /// help. Answer `PayCost` with a payment of mana; with none, the
    /// spell isn't cast and nobody has paid anything (734.1).
    PayAssisted {
        player: PlayerId,
        spell: ObjectId,
        mana: ManaCost,
    },
    /// Rules 601.2c / 602.2b: `caster` is casting a spell or activating an
    /// ability of `source` ("target creature of an opponent's choice",
    /// `TargetSpec::chosen_by_opponent`): `player`, their opponent, chooses
    /// its target at `index` among `candidates` (those with which the
    /// action is legal). Answer `ChooseOption` with an index
    /// into `candidates`; the cast or activation then goes on with it.
    ChooseTargetOfOpponentsChoice {
        player: PlayerId,
        caster: PlayerId,
        source: ObjectId,
        index: usize,
        candidates: Vec<crate::target::Target>,
    },
    /// Rules 605.3a / 106.4: `activator`'s action activates the
    /// mana ability `ability` of `source` ("choose a player. That player
    /// adds one mana of any color they choose") for `player`, who chooses
    /// the color among `options` before the action goes on. Answer
    /// `ChooseOption` with an index into `options`.
    ChooseManaForChosenPlayer {
        player: PlayerId,
        activator: PlayerId,
        source: ObjectId,
        ability: usize,
        options: Vec<crate::mana::ManaType>,
    },
    /// Rules 702.158c / 704.5u: choose a sector designation for the creature
    /// `object`, with those `chosen` already in the same check of
    /// state-based actions (they're all given at once, 704.3). Answer
    /// `ChooseOption` with an index into `Sector::ALL` (alpha, beta, gamma).
    ChooseSector {
        player: PlayerId,
        object: ObjectId,
        chosen: Vec<(ObjectId, crate::mechanics::sector::Sector)>,
    },
    /// Rules 706.2, 706.6, 706.8b: `roller` rolled dice with this many
    /// sides, showing `results` before what `player` may still do to them:
    /// change one, choose the one to ignore, or, of the results stored on a
    /// permanent, pick those to reroll. One thing at a time, asked again
    /// while there's more. Answer `ChooseOption` with an index into
    /// `options`.
    DiceRolled {
        player: PlayerId,
        roller: PlayerId,
        sides: u32,
        results: Vec<i32>,
        options: Vec<crate::mechanics::dice::RollOption>,
    },
    /// Rule 103.6: actions from the opening hand ("you may begin the game
    /// with it on the battlefield"). Answer with `ChooseObjects` naming any
    /// subset of `candidates`. With `exiling_for`, it's the follow-up "if
    /// you do, exile a card from your hand" (103.6a) of the cards listed
    /// there (each with how many) that began the game on the battlefield:
    /// name as many of `candidates` (the cards in hand) as they ask for in
    /// all (all of them, if fewer).
    OpeningHand {
        player: PlayerId,
        candidates: Vec<ObjectId>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        exiling_for: Vec<(ObjectId, u32)>,
    },
    /// Rule 615.7: two or more `sources` would deal damage (each listed
    /// with how much) at the same time to `recipient`, which a prevention
    /// or redirection shield (the continuous effect with timestamp
    /// `shield`; 614.9) protects from less than all of it; `player`, the
    /// shielded player or the permanent's controller, chooses which
    /// `amount` of it the shield prevents (or redirects). Asked only when the choice can change the outcome. Answer
    /// with `ChooseObjects` naming a source once for each 1 of its damage
    /// to prevent: `amount` in all, each source at most as often as its
    /// damage. Then the damage is dealt.
    PreventionShieldChoice {
        player: PlayerId,
        shield: u64,
        recipient: Target,
        sources: Vec<(ObjectId, u32)>,
        amount: u32,
    },
    /// Rules 615.7 / 614.9: damage would be dealt at the same time to two
    /// or more `recipients` (players or permanents, each listed with how
    /// much of the damage the shield applies to) that one prevention or
    /// redirection shield (the continuous effect with timestamp `shield`)
    /// protects, more than the `amount` left of it; `player`, the shield's
    /// controller, chooses which `amount` of that damage it applies to
    /// (Harm's Way: "the next 2 damage that a source of your choice would
    /// deal to you and/or permanents you control"). Asked only when the
    /// choice can change the outcome. Answer with `ChooseTargets` naming a
    /// recipient once for each 1 of its damage: `amount` in all, each at
    /// most as often as its damage. A recipient dealt damage by several
    /// sources may then be asked about with `PreventionShieldChoice`, for
    /// its part. Then the damage is dealt.
    ShieldRecipientChoice {
        player: PlayerId,
        shield: u64,
        recipients: Vec<(Target, u32)>,
        amount: u32,
    },
    /// Rules 614.1a / 616.1: `object` (named `name`) would be put into a
    /// graveyard, and a replacement effect says `player` (its controller,
    /// the effect's "you") may have `instead` happen to it instead
    /// (`Instead::Optional`). Asked before the event: answer `ChooseOption`
    /// 1 to apply it, 0 not to. The action under way
    /// (`GameState::under_way`) then happens again from the start with the answer (`object` may be one
    /// that action itself brings, so it needn't be in the state yet).
    OptionalReplacement {
        player: PlayerId,
        object: ObjectId,
        name: String,
        instead: Box<crate::ability::Instead>,
    },
    /// Rules 614.1a / 614.9: `source` would deal `amount` damage to `target`,
    /// and an effect says `player` may have that damage dealt to `to`
    /// instead (`Instead::Optional` with a redirection). Asked before the
    /// damage: answer `ChooseOption` 1 to have it dealt to `to`, 0 not to.
    /// The action under way (`GameState::under_way`) then happens again
    /// from the start with the answer.
    OptionalRedirection {
        player: PlayerId,
        source: ObjectId,
        target: Target,
        amount: i32,
        to: Target,
    },
    /// Rules 614.1a / 608.2d: a replacement effect's instructions, followed
    /// in place of an event of the action under way, ask `player` a choice
    /// (`choice`, answered as for `EffectChoice`: "sacrifice that many
    /// permanents instead"); `source` is the replacement effect's source.
    /// Asked before the event: the action under way
    /// (`GameState::under_way`) then happens again from the start with the answer.
    ReplacementEffectChoice {
        player: PlayerId,
        source: ObjectId,
        choice: EffectChoice,
    },
    /// Rule 401.4: replacement effects put `cards` (each with its name, in
    /// `names`) into `player`'s library at the same time, on top (`bottom`:
    /// on the bottom); as their owner, `player` orders them. Answer
    /// `ChooseObjects` with all of them, the one to end up highest first.
    /// The ids are the cards as they are before the action under way
    /// (`GameState::under_way`), which then happens again from the start with the
    /// order. The library's owner doesn't reveal the order.
    OrderLibraryCards {
        player: PlayerId,
        cards: Vec<ObjectId>,
        names: Vec<String>,
        bottom: bool,
    },
    /// Rule 404.3: `cards` (each with its name, in `names`) are put into
    /// `player`'s graveyard at the same time; as their owner, `player`
    /// orders them. Answer `ChooseObjects` with all of them, the one to end
    /// up on top first. Asked only in a game with a card that looks at the
    /// order of a graveyard (`CardTable::reads_graveyard_order`). The ids
    /// are the cards as they are before the action under way,
    /// which then happens again from the start with the order; an id no
    /// object has yet is a card that the action itself moved before, or a
    /// melded permanent's second card (713.8a).
    OrderGraveyardCards {
        player: PlayerId,
        cards: Vec<ObjectId>,
        names: Vec<String>,
    },
    /// Rules 615.10 / 615.7: `source` would deal damage at the same time to
    /// two or more `recipients` (players or permanents, each listed with
    /// the damage) that a static ability (`prevention`'s ability number
    /// `ability`) protects together, "prevent N of that damage" counting
    /// all of it (`PreventionAmount::NPerSource`; Cover of Winter), more
    /// than the `amount` it prevents; `player`, the ability's controller,
    /// divides that `amount` among them. Asked only when the division can
    /// change the outcome. Answer with `ChooseTargets` naming a recipient
    /// once for each 1 of its damage to prevent: `amount` in all, each at
    /// most as often as its damage. Then the damage is dealt.
    PreventionDivisionChoice {
        player: PlayerId,
        prevention: ObjectId,
        ability: usize,
        source: ObjectId,
        recipients: Vec<(Target, u32)>,
        amount: u32,
    },
    /// Rules 615.1 / 616.1: `source` would deal `damage` to `recipient`
    /// and a static ability (`prevention`'s ability number `ability`) says
    /// "you may prevent [some] of that damage" (`PreventionAmount::Optional`;
    /// Battletide Alchemist); `player`, its controller, chooses whether it
    /// prevents `amount` of it. Answer with `ChooseOption`: 1 to prevent,
    /// 0 not to. Then the damage is dealt.
    OptionalPreventionChoice {
        player: PlayerId,
        prevention: ObjectId,
        ability: usize,
        source: ObjectId,
        recipient: Target,
        damage: u32,
        amount: u32,
    },
}

/// The action that stopped at the pending question (`engine::ask`). Nothing it
/// did stays: once the question is answered, it happens again from where it
/// was taken, with every answer so far.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ActionUnderWay {
    pub action: crate::action::GameAction,
    /// The state the action was taken in (without its card table, which is the
    /// asking state's), when the question shows the game as
    /// it is in the middle of the action; `None` when it's asked before the
    /// action does anything: then the state asking it is that state, but for
    /// `pending` and `priority`, kept here.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "start_without_cards"
    )]
    pub from: Option<Box<GameState>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending: Option<Decision>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priority: Option<PlayerId>,
    /// The questions it asked before this one, in order, each with its answer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<(Decision, crate::action::GameAction)>,
    /// How much of the log was given with the earlier questions
    /// (`GameState::log` is each `apply` call's own).
    #[serde(default, skip_serializing_if = "crate::event::is_zero_usize")]
    pub logged: usize,
}

/// `ActionUnderWay::from`, whose cards are the asking state's: its card table
/// isn't completed as a saved state's is.
fn start_without_cards<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Box<GameState>>, D::Error> {
    struct Start(GameState);
    impl<'de> Deserialize<'de> for Start {
        fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            let mut state = GameState::deserialize(d)?;
            crate::engine::control::update_older_save(&mut state);
            Ok(Start(state))
        }
    }
    Ok(Option::<Start>::deserialize(d)?.map(|start| Box::new(start.0)))
}

/// The questions of the action being carried out (`engine::ask`).
#[doc(hidden)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asking {
    /// Those answered, in the order the action asks them.
    pub answers: Vec<(Decision, crate::action::GameAction)>,
    /// How many of them it has come to.
    pub used: usize,
    /// The first one not answered yet, and, if it's to be asked in the
    /// middle of the action, the state it was met in.
    pub question: Option<(Decision, Option<Box<GameState>>)>,
    /// How much of the log was given with the questions answered.
    pub logged: usize,
    /// Why the last answer isn't one.
    pub refused: Option<crate::error::InvalidAction>,
    /// The state the last question answered was asked in, if it was in the
    /// middle of the action.
    pub shown: Option<Box<GameState>>,
    /// This state only finds out what would happen: nobody is asked.
    pub supposing: bool,
    /// Rule 734.1: the caster doesn't pay for the spell they're casting:
    /// it's as if they hadn't begun to cast it.
    pub rewound: bool,
}

/// Rules 401.4 / 404.3: a card put into its owner's library or graveyard
/// during the current group of simultaneous events, for its owner to order
/// with the others put there (`GameState::arrivals`): `card` was its id
/// before it moved (a melded permanent's second card, 713.8a, which had
/// none: its new one), `now` is its id there.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrival {
    pub card: ObjectId,
    pub now: ObjectId,
    pub owner: PlayerId,
    pub place: ArrivalPlace,
}

/// Where an `Arrival` was put.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrivalPlace {
    LibraryTop,
    LibraryBottom,
    Graveyard,
}

impl Decision {
    /// Rule 509.1: `player` declares their own blockers.
    pub fn declare_blockers(player: PlayerId) -> Decision {
        Decision::DeclareBlockers {
            player,
            defending: None,
            proposed: vec![],
        }
    }

    pub fn player(&self) -> PlayerId {
        match self {
            Decision::Mulligan { player }
            | Decision::PutOnBottom { player, .. }
            | Decision::DeclareAttackers { player }
            | Decision::ChooseAttackers { player, .. }
            | Decision::DivideBlockers { player, .. }
            | Decision::DeclareBlockers { player, .. }
            | Decision::AssignCombatDamage { player, .. }
            | Decision::Discard { player, .. }
            | Decision::LegendRule { player, .. }
            | Decision::EffectChoice { player, .. }
            | Decision::TriggerTargets { player, .. }
            | Decision::TriggerMode { player, .. }
            | Decision::EnterChoice { player, .. }
            | Decision::EnterAsCopy { player, .. }
            | Decision::EnterExiling { player, .. }
            | Decision::EnterSacrificing { player, .. }
            | Decision::EnterRevealing { player, .. }
            | Decision::EnterOnlyIf { player, .. }
            | Decision::EnterChooseObject { player, .. }
            | Decision::ChoosePlayer { player, .. }
            | Decision::ChooseEnchanted { player, .. }
            | Decision::MaySkipStep { player, .. }
            | Decision::UntapStep { player, .. }
            | Decision::MaySkipTurn { player, .. }
            | Decision::Miracle { player, .. }
            | Decision::RevealDrawn { player, .. }
            | Decision::ChooseSpellMode { player, .. }
            | Decision::Assist { player, .. }
            | Decision::PayAssisted { player, .. }
            | Decision::ChooseTargetOfOpponentsChoice { player, .. }
            | Decision::ChooseManaForChosenPlayer { player, .. }
            | Decision::DiceRolled { player, .. }
            | Decision::ChooseSector { player, .. }
            | Decision::OpeningHand { player, .. }
            | Decision::PreventionShieldChoice { player, .. }
            | Decision::ShieldRecipientChoice { player, .. }
            | Decision::OptionalReplacement { player, .. }
            | Decision::OptionalRedirection { player, .. }
            | Decision::ReplacementEffectChoice { player, .. }
            | Decision::OrderLibraryCards { player, .. }
            | Decision::OrderGraveyardCards { player, .. }
            | Decision::PreventionDivisionChoice { player, .. }
            | Decision::OptionalPreventionChoice { player, .. } => *player,
        }
    }
}

impl Decision {
    /// Rule 608.2d: the choice a spell's or ability's instructions ask, and
    /// who makes it: while it resolves (`EffectChoice`) or while a
    /// replacement effect's instructions are followed
    /// (`ReplacementEffectChoice`), answered the same way.
    pub fn effect_choice(&self) -> Option<(PlayerId, &EffectChoice)> {
        match self {
            Decision::EffectChoice { player, choice, .. }
            | Decision::ReplacementEffectChoice { player, choice, .. } => Some((*player, choice)),
            _ => None,
        }
    }
}

/// Rule 502.3: "[players] can't untap more than `max` [of these]" in an
/// untap step: the candidates it counts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct UntapLimit {
    pub among: Vec<ObjectId>,
    pub max: u32,
}

/// A card found searching a library and/or outside the game (rules
/// 701.23a, 400.11b).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum FoundCard {
    /// A card in the library.
    Library(ObjectId),
    /// A card outside the game: an index into its owner's `sideboard`.
    Outside(usize),
    /// A card in the searching player's graveyard.
    Graveyard(ObjectId),
}

/// `true`, as a serde default.
fn yes() -> bool {
    true
}

/// Whether a flag that defaults to `true` is `true` (left out when saved).
fn is_yes(b: &bool) -> bool {
    *b
}

/// A pending decision in words (`queries::pending_description`), addressed
/// to the player deciding ("you", "your opponent").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DecisionDescription {
    /// The card the decision is for, when there is one: the resolving
    /// spell or the resolving ability's source, the permanent entering, the
    /// source of the trigger being put on the stack ("Tweeze").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// What is decided, as an instruction to the deciding player ("Choose
    /// new targets for the copy of Tweeze", "Discard a card", "Scry 2"),
    /// or, for a "you may", what may be done ("Search your library for a
    /// basic land card, reveal it, then shuffle and put that card on
    /// top.").
    pub text: String,
    /// More about it, when there is more to say ("It targets your
    /// opponent; you may keep that target.").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// What tells the objects to choose from apart, for a choice among
    /// objects that look the same (the legend rule's): "Already on the
    /// battlefield, tapped", "Just entered".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<ObjectNote>,
}

/// A few words about one of the objects a decision chooses from, to show
/// with it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ObjectNote {
    pub object: ObjectId,
    pub text: String,
}

/// What a spell's, ability's or cost's text calls the objects a question
/// chooses among ("a creature", "basic land cards"). The question lists the
/// ones there are, which doesn't say it: with only creatures to sacrifice
/// for "sacrifice a permanent", or the other way around, the words would be
/// wrong. Only for the words (`queries::pending_description`): the
/// candidates are the legal answers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Wanted {
    pub filter: crate::target::ObjectFilter,
    /// Who "you" is in it (rule 109.5), who may not be the player choosing.
    pub you: PlayerId,
    /// "Any number of" them (rule 107.1c), where the question's own number
    /// is as many as there are.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_number: bool,
}

/// What a player is being asked while an effect resolves.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum EffectChoice {
    /// Choose exactly `count` cards from your hand to discard (701.9b);
    /// with `optional`, choosing none declines ("you may discard").
    /// `then` runs if a card was discarded, `otherwise` if none was.
    Discard {
        count: usize,
        optional: bool,
        /// "Any number": choose up to `count` (none included).
        #[serde(default)]
        up_to: bool,
        then: Option<Box<Effect>>,
        otherwise: Option<Box<Effect>>,
    },
    /// Of the cards being discarded (`discarded`), choose those put on top
    /// of the library instead of into the graveyard ("you may put it on top
    /// of your library instead"). Answer with `ChooseObjects`; `then` /
    /// `otherwise` follow as for `Discard`.
    DiscardToLibrary {
        discarded: Vec<ObjectId>,
        then: Option<Box<Effect>>,
        otherwise: Option<Box<Effect>>,
    },
    /// Rules 701.21a / 701.9a: sacrifice one of `candidates` that's a
    /// permanent or discard one that's a card in hand, or choose none to
    /// decline; `then` runs if they did, `otherwise` if not. Answer with
    /// `ChooseObjects`.
    SacrificeOrDiscard {
        candidates: Vec<ObjectId>,
        then: Option<Box<Effect>>,
        otherwise: Option<Box<Effect>>,
        /// What the text calls the permanents that may be sacrificed, if any
        /// may, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sacrifice: Option<Wanted>,
        /// What it calls the cards that may be discarded, if any may.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        discard: Option<Wanted>,
    },
    /// Rule 701.4a: behold one of `candidates` (matching cards in the
    /// player's hand, matching permanents they control), or none to
    /// decline; `then` runs if they beheld, `otherwise` if not. Answer with
    /// `ChooseObjects`.
    Behold {
        candidates: Vec<ObjectId>,
        then: Option<Box<Effect>>,
        otherwise: Option<Box<Effect>>,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Rules 701.68a-b: blight `counters`: choose one of `candidates` (the
    /// creatures the player controls that can have the counters) to put
    /// that many -1/-1 counters on; with `optional`, choosing none declines
    /// ("you may blight"). `then` runs if they blighted (the creature is
    /// `Objects::LastChosen`, 701.68c), `otherwise` if not. Answer with
    /// `ChooseObjects`.
    Blight {
        counters: u32,
        candidates: Vec<ObjectId>,
        optional: bool,
        then: Option<Box<Effect>>,
        otherwise: Option<Box<Effect>>,
    },
    /// Choose exactly `count` of `candidates` to sacrifice (701.21a); with
    /// `optional`, choosing none declines ("you may sacrifice"). `then`
    /// runs if something was sacrificed.
    Sacrifice {
        count: usize,
        candidates: Vec<ObjectId>,
        optional: bool,
        then: Option<Box<Effect>>,
        /// Runs if the (optional) sacrifice is declined.
        otherwise: Option<Box<Effect>>,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// The card's owner puts it on the top (option 0) or bottom (option 1)
    /// of their library. Answer with `ChooseOption`.
    TopOrBottom {
        card: ObjectId,
        /// Option 0 puts it this many from the top instead ("second from
        /// the top or on the bottom", rule 401.7); none: on top.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from_top: Option<u32>,
        /// Rule 701.30c: the card was revealed clashing; it is on top of
        /// the library already, so option 0 leaves it there, and the
        /// choice moves nothing the resolving instructions refer to.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        clash: bool,
    },
    /// Rule 702.140c: the resolving mutating creature spell `card` merges
    /// with `creature`: over it (option 0) or under it (option 1). Answer
    /// with `ChooseOption`.
    MutateOver { card: ObjectId, creature: ObjectId },
    /// Choose any number of `candidates` to tap (rule 107.3f: the number is
    /// X). Answer with `ChooseObjects`.
    TapAnyNumber {
        candidates: Vec<ObjectId>,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Rules 707.12 / 112.1b: cast `copy` (a copy of a card, in the card's
    /// zone) now, answering with `CastSpell` naming it (`free`: without
    /// paying its mana cost), or decline with `ChooseOption` 0.
    CastCopy { copy: ObjectId, free: bool },
    /// Rule 707.12: cast one of `copies` (copies of `originals`, in the same
    /// order) without paying its mana cost (with `paying_costs`, paying its
    /// costs, 601.2f-h), answering with `CastSpell` naming it, or stop with
    /// `ChooseOption` 0. Copies not cast cease to exist; after a cast the
    /// rest are offered again as long as their mana value fits what's left
    /// of the total.
    CastOneOfCopies {
        copies: Vec<ObjectId>,
        originals: Vec<ObjectId>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        paying_costs: bool,
    },
    /// Rule 608.2g: "you may cast any number of spells from among them":
    /// cast one of `cards` (`free`: without paying its mana cost),
    /// answering with `CastSpell` naming it (the rest are offered again),
    /// or stop with `ChooseOption` 0. "You may play lands and cast spells
    /// from among them" (rule 305.1): play one of `lands` with `PlayLand`
    /// naming it (on your turn, as one of your land plays, 305.2).
    CastAnyOf {
        cards: Vec<ObjectId>,
        free: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        lands: Vec<ObjectId>,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
        /// How many more may be cast ("up to two"); none: any number.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<u32>,
        /// "With total mana value N or less": of those still to be cast.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        together: Vec<crate::target::Together>,
    },
    /// "[Player] casts it [without paying its mana cost] if able": cast
    /// `card` now with `CastSpell` (608.2g), or answer `ChooseOption` 0 if
    /// they can't — or, rule 118.8c, if its mandatory additional cost
    /// involves cards with a stated quality in a hidden zone.
    /// With `optional` ("you may cast it"), `ChooseOption` 0 declines
    /// whether or not it could be cast.
    CastIfAble {
        card: ObjectId,
        /// "You may cast a spell from your hand": the other cards it may be
        /// instead of `card`, on the same terms. One of them all is cast.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        or: Vec<ObjectId>,
        free: bool,
        #[serde(default)]
        optional: bool,
        /// Rule 118.9: it may be cast only by paying this rather than its
        /// mana cost (miracle, 702.94a; "by discarding a card rather than
        /// paying its mana cost"), with its `alternative`.
        #[serde(
            default,
            deserialize_with = "crate::effect::offered_or_mana_cost",
            skip_serializing_if = "Option::is_none"
        )]
        cost: Option<crate::effect::OfferedCost>,
        /// Rules 712.8a / 712.6b: it's cast transformed: the spell has its
        /// back face up (the engine turns it over as it's cast; the
        /// `CastSpell` names the card as it is, with `back_face` false).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        transformed: bool,
        /// Rule 701.18b: "[player] plays it": it may also be played as a
        /// land, with `PlayLand` (they can play one now).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        land: bool,
        /// "The player can activate mana abilities only if they're from
        /// [these] and only if mana they produce is spent to play that
        /// card".
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mana_from: Option<crate::target::ObjectFilter>,
        /// Rule 708.4: it's cast face down (the engine turns it so).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        face_down: bool,
    },
    /// Choose up to `max` of `candidates` to untap. Answer with `ChooseObjects`.
    Untap {
        candidates: Vec<ObjectId>,
        max: usize,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Choose new targets for the spell or ability at stack index `entry`
    /// (rule 115.7 for "change the target", 707.10c for a copy). Answer with
    /// `ChooseTargets`; the same targets may be given again (115.7d: "choose
    /// new targets" may leave any of them unchanged). Asked only if it has a
    /// target: how many it has was settled as it was cast (601.2c).
    NewTargets {
        entry: usize,
        /// What it targets, each spec asking for just as many as it has
        /// (`TargetSpec::max_count` with `exact_count`, for "any number"):
        /// none where none was chosen.
        specs: Vec<TargetSpec>,
        /// Its targets now, one per spec (`Target::Unchosen` for one left
        /// unchosen). Unless `must_change`, changing them is optional, and
        /// answering `ChooseTargets` with these keeps them (rule 115.7d); a
        /// client takes them from here, never from the stack.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        current: Vec<Target>,
        /// Rule 115.7a: "change the target(s)": every target must change
        /// to another legal one (the choice is offered only when each one
        /// can); answering with any of `current` kept is refused.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        must_change: bool,
        /// Rule 707.10c: the entry is a copy just created, put onto the
        /// stack with the targets chosen now, so each of them becomes a
        /// target of it (115.1); otherwise (115.7) only targets that
        /// changed do.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        copy: bool,
    },
    /// Separate `cards` into piles (rule 700.3): answer with
    /// `ChooseObjects` naming the cards in the next pile (pile
    /// `made.len() + 1` of `piles`); once one pile is left to make, the
    /// rest form it, so each card is in exactly one pile (700.3a) and any
    /// may be empty (700.3d). With more than two piles the same decision is
    /// asked again for the cards not yet in a pile. Piles aren't objects
    /// and the cards stay where they are meanwhile (700.3b-c). `chooser`
    /// then picks a pile (or one is picked at random, `at_random`).
    SeparatePiles {
        cards: Vec<ObjectId>,
        chooser: PlayerId,
        chosen: CardDestination,
        other: CardDestination,
        /// The cards named are the face-down pile; the rest are turned face
        /// up for every player (rule 406.3; `Effect::SeparatePiles`).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        face_down_pile: bool,
        /// Every pile is face down: only the player separating the cards
        /// sees them (`Effect::SeparatePiles`).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        all_face_down: bool,
        /// How many piles in all (rule 700.3).
        #[serde(
            default = "crate::effect::two_piles",
            skip_serializing_if = "crate::effect::is_two_piles"
        )]
        piles: u32,
        /// The piles already made, in order.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        made: Vec<Vec<ObjectId>>,
        /// The pile is then chosen at random, not by `chooser`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        at_random: bool,
        /// The chosen pile joins `Objects::LastChosen` (rule 608.2e).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        add_to_chosen: bool,
        /// The pile is chosen later, once every player has separated theirs
        /// (`Effect::SeparatePiles::choose_later`).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        choose_later: bool,
    },
    /// Choose a pile (rule 608.2d): answer with `ChooseOption`, the index
    /// of the pile. The chosen pile goes to `chosen`, the others to
    /// `other`.
    ChoosePile {
        piles: Vec<Vec<ObjectId>>,
        chosen: CardDestination,
        other: CardDestination,
        /// The chosen pile joins `Objects::LastChosen` (rule 608.2e).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        add_to_chosen: bool,
    },
    /// Choose which of the exiled `candidates` you may play. Answer with
    /// `ChooseObjects` (between 1 and `max`, or fewer if fewer exist).
    GrantPlay {
        candidates: Vec<ObjectId>,
        max: usize,
        until: crate::effect::PlayUntil,
        free: bool,
        cast_only: bool,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Choose exactly `count` of `candidates` (or `count` of each permanent
    /// type present, with `per_type`: one with several types is chosen for any
    /// of them, or for all). Answer with `ChooseObjects`.
    ChooseObjects {
        candidates: Vec<ObjectId>,
        count: usize,
        per_type: bool,
        /// Up to `count` may be chosen, none included.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        up_to: bool,
        /// Requirements on the chosen objects as a whole (rule 608.2d),
        /// amounts already computed.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        together: Vec<crate::target::Together>,
        /// The chosen objects join those chosen before them (other
        /// players' choices for the same action, rules 608.2e, 101.4).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        add_to_chosen: bool,
        /// The chosen object gets a counter of this kind (rule 122.6: "put
        /// a counter of that kind on either of those tokens"), which the
        /// question names.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        counter: Option<crate::object::CounterKind>,
        /// The counter is removed from each chosen object rather than put on
        /// it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        counter_removed: bool,
        /// What it's chosen for, when the question says so.
        #[serde(default, skip_serializing_if = "ChosenFor::is_nothing")]
        chosen_for: ChosenFor,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Scry: `looked` are the top cards; choose which go to the bottom, in
    /// order (701.22a): any number of them (107.1c), zero included. The rest stay on top in their current order.
    Scry { looked: Vec<ObjectId> },
    /// Fateseal (701.29a): as `Scry`, on the library of the cards' owner,
    /// another player; no "whenever you scry" (701.22d).
    Fateseal { looked: Vec<ObjectId> },
    /// Surveil: choose which of `looked` go to the graveyard (701.25a).
    Surveil { looked: Vec<ObjectId> },
    /// Choose between `min` and `max` of `candidates`; chosen cards go to
    /// `destination`, the rest of `looked` to `rest`. Of several put on top
    /// of a library, the first named ends up on top (401.4).
    ChooseCards {
        min: usize,
        max: usize,
        candidates: Vec<ObjectId>,
        looked: Vec<ObjectId>,
        destination: CardDestination,
        rest: RestDestination,
        /// Requirements on the chosen cards as a whole (rule 608.2d), amounts
        /// already computed: "with different names" (201.2c), "with total
        /// mana value 6 or less".
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        together: Vec<crate::target::Together>,
        /// For a search of several zones (`CardSource::Several`), the
        /// libraries `RestDestination::ShuffleLibrary` shuffles: those
        /// searched (rule 701.23a; "if you search your library this way,
        /// shuffle"). `None`: the library the cards were looked at in.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        shuffles: Option<Vec<PlayerId>>,
        /// The chosen cards are revealed to every player (rule 701.20a)
        /// before they go to `destination`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        reveals: bool,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Rule 400.11b: choose one of the cards `player` owns outside the game
    /// (indexes into their `sideboard`) to put into their hand, or on top
    /// of their library (`to`), or one of `objects` ("or choose a face-up
    /// artifact card you own in exile", 406.3). Answer `ChooseOption` with
    /// an index into `candidates`, `candidates.len()` plus an index into
    /// `objects`, or `candidates.len() + objects.len()` to choose none.
    FromOutsideGame {
        player: PlayerId,
        candidates: Vec<usize>,
        #[serde(default = "crate::effect::CardDestination::hand")]
        to: crate::effect::CardDestination,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        objects: Vec<ObjectId>,
        /// "Up to N cards": how many may still be chosen, this one
        /// included (1 when only one card comes in).
        #[serde(default = "one_play", skip_serializing_if = "is_one_play")]
        remaining: u32,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Rule 400.11b: `player` may reveal `count` cards they own from outside
    /// the game with different names, one at a time: answer `ChooseOption`
    /// with an index into `candidates` (indexes into their `sideboard`), or,
    /// before revealing any, `candidates.len()` to reveal none. `chooser`
    /// then chooses the one put into `player`'s hand.
    RevealFromOutsideGame {
        player: PlayerId,
        candidates: Vec<usize>,
        revealed: Vec<usize>,
        count: usize,
        chooser: PlayerId,
    },
    /// Rule 400.11b: choose which of the cards `player` revealed from
    /// outside the game (indexes into their `sideboard`) they put into their
    /// hand: answer `ChooseOption` with an index into `revealed`.
    ChooseRevealedFromOutsideGame {
        player: PlayerId,
        revealed: Vec<usize>,
    },
    /// Rules 701.23a / 400.11b: `player` searches their library and/or
    /// outside the game (and their graveyard) for `count` cards, one at a
    /// time: answer `ChooseOption` with an index into `library` followed by
    /// `outside` (indexes into their `sideboard`) followed by `graveyard`,
    /// or, before finding any, `library.len() + outside.len() +
    /// graveyard.len()` to find none. `chooser` then chooses `to_hand` of
    /// the found cards (`ChooseFoundCards`). The library is shuffled at the
    /// end only if it was searched (`shuffle`).
    SearchWithOutsideGame {
        player: PlayerId,
        library: Vec<ObjectId>,
        outside: Vec<usize>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        graveyard: Vec<ObjectId>,
        #[serde(default = "yes", skip_serializing_if = "is_yes")]
        shuffle: bool,
        found: Vec<FoundCard>,
        count: usize,
        /// Rule 201.2c: each found card has a name different from the
        /// others' (the candidates already exclude the found cards' names).
        different_names: bool,
        chooser: PlayerId,
        to_hand: usize,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Rule 608.2d: choose, one at a time, `count` more of the cards
    /// `player` found (`SearchWithOutsideGame`): answer `ChooseOption` with
    /// an index into `found` (those not chosen yet). The chosen cards
    /// (`picked` so far) go to `player`'s hand, the rest are shuffled into
    /// their library.
    ChooseFoundCards {
        player: PlayerId,
        found: Vec<FoundCard>,
        picked: Vec<FoundCard>,
        count: usize,
        /// Whether the library was searched, so is shuffled at the end.
        #[serde(default = "yes", skip_serializing_if = "is_yes")]
        shuffle: bool,
    },
    /// Rule 122.1: which counters to remove from `from`, a permanent or a
    /// player (whose counters are poison counters, 122.1f) ("remove up to
    /// N counters"): answer `ChooseOption` with an index into `options`,
    /// each a number of counters of each kind (the first removes none).
    /// (States saved when only a permanent could be named have it as
    /// `object`, a bare id.)
    RemoveCounters {
        #[serde(alias = "object", deserialize_with = "crate::target::target_or_object")]
        from: crate::target::Target,
        options: Vec<Vec<(crate::object::CounterKind, u32)>>,
        /// They're moved onto this permanent (rule 122.5,
        /// `Effect::MoveChosenCounters`, `Effect::MoveAnyCounters`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        onto: Option<ObjectId>,
    },
    /// Rules 122.6 / 608.2d: "choose a counter on [`object`]" (a kind of
    /// counter it has; `Effect::AnotherCounterOfChosenKind`): answer
    /// `ChooseOption` with an index into `options`; another counter of that
    /// kind is put on it.
    ///
    /// With `moving` (rule 122.5, `Effect::MoveCounters` with no kind),
    /// counters of the chosen kind move from `object` onto `onto` instead:
    /// `moving` is that effect, run with the kind chosen. It is also the
    /// choice of removing or adding one of the kind chosen ("remove that
    /// counter or put another of those counters on it", 608.2d).
    CounterKind {
        object: ObjectId,
        options: Vec<crate::object::CounterKind>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        onto: Option<ObjectId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        moving: Option<Box<crate::effect::Effect>>,
        /// "You may": the option after the last of `options` is none.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        optional: bool,
    },
    /// Rule 508.4: choose what `creatures[0]`, put onto the battlefield
    /// attacking (or stated to be attacking), attacks: answer `ChooseOption`
    /// with an index into `options`. The rest of `creatures` are asked
    /// about next, one at a time.
    AttackTarget {
        creatures: Vec<ObjectId>,
        options: Vec<crate::object::AttackTarget>,
        /// "Attacking [this player] or a planeswalker they control": the
        /// rest are limited to it too. `None`: anything they can attack.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        of: Option<PlayerId>,
    },
    /// Rules 701.14a / 608.2d: "each of those tokens fights a different one
    /// of those creatures": choose which of `candidates` fights `with`.
    /// Answer `ChooseObjects` with one of them.
    Fight {
        with: ObjectId,
        candidates: Vec<ObjectId>,
    },
    /// Rules 608.2d / 120.1: "[from] deals `amount` damage to that player
    /// or a planeswalker that player controls": choose which. Answer
    /// `ChooseOption` with 0 for `player`, or `i + 1` for
    /// `planeswalkers[i]`.
    DamageRecipient {
        player: PlayerId,
        planeswalkers: Vec<ObjectId>,
        from: crate::effect::Objects,
        amount: crate::effect::Amount,
    },
    /// Rule 612.1: choose which word to replace with which in the text of
    /// `affected`: answer `ChooseOption` with an index into `options`.
    ChangeText {
        affected: Vec<ObjectId>,
        options: Vec<(crate::effect::TextWord, crate::effect::TextWord)>,
        /// Rule 611.2a: the change lasts until end of turn, not
        /// indefinitely.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        until_end_of_turn: bool,
    },
    /// Rules 612.1 / 612.2a: name the creature type to replace (`from` is
    /// `None`), then the one replacing it, in the text of `affected`; with
    /// `to`, the effect says that one. Answer each with `ChooseName`.
    ChangeCreatureType {
        affected: Vec<ObjectId>,
        from: Option<String>,
        not_to: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<String>,
    },
    /// Rule 608.2d: name a creature type (205.3m) for "choose a creature
    /// type". Answer with `ChooseName`.
    CreatureType,
    /// Rule 608.2d: name one of these creature types ("choose Human,
    /// Merfolk, or Goblin"). Answer with `ChooseName`. `secretly`: the
    /// choice is hidden from the other players until it's revealed
    /// (`GameObject::chosen_secretly_by`); a client keeps the answer
    /// private.
    CreatureTypeAmong { among: Vec<String>, secretly: bool },
    /// Rule 608.2d: name a creature type (205.3m) other than these ("choose
    /// a creature type other than Wall"). Answer with `ChooseName`.
    CreatureTypeOtherThan { other_than: Vec<String> },
    /// Rules 608.2d / 201.4: name a card (of the kind: `CardName`,
    /// `NonlandCardName` or `LandCardName`) for "choose a card name".
    /// Answer with `ChooseName`.
    CardName {
        kind: crate::ability::EnterChoiceKind,
    },
    /// Rules 608.2d / 105.1: "choose a color" as it resolves: answer
    /// `ChooseOption` with an index into `Color::ALL` (white, blue, black,
    /// red, green).
    Color,
    /// Rules 608.2d / 205.2a: "choose a card type" as it resolves: answer
    /// `ChooseOption` with an index into `CardType::ALL`.
    CardType,
    /// Rule 608.2d: "for each player, choose friend or foe": for `of`.
    /// Answer `ChooseOption` with 0 for friend, 1 for foe.
    FriendOrFoe { of: PlayerId },
    /// Rules 608.2d / 110.4: "choose a permanent type" as it resolves:
    /// answer `ChooseOption` with an index into `CardType::PERMANENT_TYPES`.
    PermanentType,
    /// Rules 608.2d / 205.2a: "choose creature or land" as it resolves:
    /// answer `ChooseOption` with an index into `among`.
    CardTypeAmong { among: Vec<crate::card::CardType> },
    /// Rules 608.2d / 105.3: "the color or colors of your choice": answer
    /// `ChooseOption` with a nonzero bitmask over `Color::ALL` (1 white, 2
    /// blue, 4 black, 8 red, 16 green).
    Colors,
    /// Rule 608.2d: "choose a number between `min` and `max`": answer
    /// `ChooseOption` with the number. With no `max`, any number from `min`
    /// up (rule 107.1; the engine takes up to `state::LARGEST_NUMBER`): a
    /// client offers a free number entry.
    Number {
        min: u32,
        max: Option<u32>,
        /// Only the chooser sees the number until every player has chosen
        /// theirs (`Effect::SecretlyChooseNumbers`): a client keeps the
        /// answer from the other players.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        secretly: bool,
    },
    /// Rule 608.2d: "secretly choose a number between 1 and 5 that hasn't
    /// been chosen" (`Effect::SecretlyChooseNumbers`), one of `among`, which
    /// a client keeps from the other players until it's revealed; or, with
    /// `guess`, which of them another player chose. Answer `ChooseOption`
    /// with an index into `among`.
    NumberAmong { among: Vec<u32>, guess: bool },
    /// Rule 701.38a: how `voter` votes (`Effect::Vote`), chosen by them or
    /// by the player an effect names: answer `ChooseOption` with an index
    /// into `options`. An object is voted for with `ChooseObjects`.
    Vote {
        voter: PlayerId,
        on: crate::mechanics::vote::Ballot,
        options: Vec<crate::mechanics::vote::VoteFor>,
        /// A client keeps the answer from the other players until the votes
        /// are revealed.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        secretly: bool,
    },
    /// Rules 608.2d / 101.4 (`Effect::BidLife`): top the high bid or let it
    /// stand. Answer `ChooseOption` with 0 to let it stand, or with a bid of
    /// more than `high` life (up to `state::LARGEST_NUMBER`): a client
    /// offers a free number entry. A bid may be more life than the bidder
    /// has.
    BidLife {
        /// The players bidding, in the order they bid.
        bidders: Vec<PlayerId>,
        /// The high bid, and whose it is.
        high: u32,
        high_bidder: PlayerId,
        /// What follows the bidding, "that player" being the high bidder.
        then: Box<Effect>,
    },
    /// Rules 605.3 / 608.2d (`Effect::ActivateManaAbilityOfEach`): activate
    /// a mana ability of one of `permanents` with `ActivateAbility`, its
    /// payment and choices as for any activation (`queries::can_activate`
    /// says which can be); it's asked again for the rest until none can be.
    /// 605.3a: nobody has to activate other mana abilities to pay for one,
    /// so with `may_stop`, when each one left needs that, `ChooseOption` 0
    /// stops.
    ActivateManaAbilities {
        /// Those whose mana ability is still to be activated.
        permanents: Vec<ObjectId>,
        may_stop: bool,
    },
    /// Rules 309.2a / 701.49a: `player` chooses the dungeon to venture into:
    /// answer `ChooseOption` with an index into `options` (dungeon cards by
    /// oracle id).
    ChooseDungeon {
        player: PlayerId,
        options: Vec<crate::card::OracleId>,
    },
    /// Rules 309.5a / 701.49b: the venture marker is at a fork of `dungeon`:
    /// answer `ChooseOption` with an index into `rooms` (room indices of
    /// the dungeon's `rooms`).
    ChooseRoom { dungeon: ObjectId, rooms: Vec<u32> },
    /// Rules 608.2d / 305.6: "the basic land type of your choice": answer
    /// `ChooseName` with Plains, Island, Swamp, Mountain or Forest.
    BasicLandType,
    /// "Choose a land type" (rule 205.3i): answer `ChooseName` with any
    /// land type.
    LandType,
    /// "Choose a planeswalker type" (rule 205.3j): answer `ChooseName` with
    /// one ("Ajani", "Jace", ...).
    PlaneswalkerType,
    /// "Choose a nonbasic land type" (rule 205.3i): `LandType`, but for the
    /// basic ones (305.6).
    NonbasicLandType,
    /// The basic land type of "choose a land type and a basic land type":
    /// answer `ChooseName`.
    SecondBasicLandType,
    /// Rules 608.2d / 120.3: divide `amount` damage from `source` among any
    /// number of `candidates`: answer `ChooseObjects` listing an object
    /// once for each point of damage it's dealt (exactly `amount` entries).
    DivideDamage {
        source: ObjectId,
        candidates: Vec<ObjectId>,
        amount: u32,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Rule 608.2d: distribute `count` `counter` counters among any number
    /// of `candidates`: answer `ChooseObjects` listing an object once for
    /// each counter it gets (exactly `count` entries, or as many as it
    /// takes if there are fewer; each listed object gets at least one).
    DistributeCounters {
        candidates: Vec<ObjectId>,
        counter: crate::object::CounterKind,
        count: u32,
        /// What the text calls the candidates, for the question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
    /// Rule 106.8: choose which half of a hybrid mana symbol to add, or
    /// (106.1a) which type of mana "one mana of any color" a resolving
    /// spell or ability adds: answer `ChooseOption` with an index into
    /// `options`; `then[i]` is what that choice adds (with any symbols still
    /// to come).
    HybridMana {
        options: Vec<crate::mana::ManaType>,
        then: Vec<crate::effect::Effect>,
    },
    /// Rule 613.7m: these permanents of the deciding player entered at the
    /// same time; answer `ChooseObjects` with all of them, earliest
    /// timestamp first. `then` are other players' groups still to order
    /// (in APNAP order).
    OrderTimestamps {
        objects: Vec<ObjectId>,
        then: Vec<(PlayerId, Vec<ObjectId>)>,
    },
    /// Rule 401.4: put `cards` on top (`bottom`: on the bottom) of their
    /// owners' libraries in the order the player chooses: answer
    /// `ChooseObjects` with all of them, the one to end up on top first.
    OrderCards { cards: Vec<ObjectId>, bottom: bool },
    /// Rule 404.2 (`Effect::ArrangeGraveyard`): put the cards of the
    /// deciding player's graveyard in the order they choose: answer
    /// `ChooseObjects` with all of them, the one to end up on top first.
    ArrangeGraveyard { cards: Vec<ObjectId> },
    /// Rule 401.4: the deciding player owns `cards`, each of which they put
    /// on their choice of the top or bottom of their library, in the order
    /// they choose. With `top` `None`, answer `ChooseObjects` with the ones
    /// for the top (any number), the one to end up on top first; the rest go
    /// on the bottom, and with two or more of them this is asked again with
    /// `top` holding the first answer and `cards` the rest: answer with all
    /// of them, the one to be highest first. `then` carries on
    /// (`Effect::PutIntoLibrariesAsChosen`).
    LibraryPositions {
        cards: Vec<ObjectId>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        top: Option<Vec<ObjectId>>,
        then: Box<Effect>,
    },
    /// "Your choice of ..." (rule 608.2d): answer `ChooseOption` with the
    /// index of one of `options`, the effect that then happens.
    ChoiceOf { options: Vec<Effect> },
    /// "You may instead ..." (rule 614.1a): whether to apply the optional
    /// replacement effect of `source`'s ability number `ability` to the
    /// event about to happen (`Instead::Optional`): answer `ChooseOption`
    /// with 1 to apply it, 0 not to. When it offers ways to apply it
    /// (`Instead::OneOf`: "you may instead [A] or [B]"), which way: option
    /// `i + 1` for its way `i`, 0 not to apply it. Its words are the
    /// ability's (`queries::pending_description`, `choice_labels`). States
    /// saved before had a `description` and `options` in words, ignored.
    ApplyReplacement { source: ObjectId, ability: usize },
    /// Rules 510.1 / 109.5: `assigner` assigns `attacker`'s combat damage
    /// rather than its controller
    /// (`StaticAbility::AssignCombatDamageOfYourAttackers`), whom another
    /// effect says "may" assign it in a way of its own: answer
    /// `ChooseOption` with 1 to do so, 0 to leave it to `assigner`.
    AssignItsDamageYourself {
        attacker: ObjectId,
        assigner: PlayerId,
    },
    /// "You may ...": answer `ChooseOption` with 1 for yes, 0 for no.
    /// `text` is the resolving ability's oracle text, if it has one, which
    /// words the question (`queries::pending_description`); states saved
    /// before it had a `description` in words, ignored.
    Optional {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        effect: Box<Effect>,
    },
    /// Proliferate (rule 701.34a): choose any number of these permanents
    /// and players (all have counters). Answer with `ChooseTargets`.
    Proliferate {
        objects: Vec<ObjectId>,
        players: Vec<PlayerId>,
    },
    /// Rules 118.12 / 118.12a: pay one of `options` (a cost with no mana to
    /// pay, such as poison counters or a random discard, or one of several
    /// costs: "unless that player discards a card or pays {2}"), or none:
    /// answer `ChooseOption` with an index into `options`, or
    /// `options.len()` to decline. A cost that asks for more (mana, which
    /// card) is asked for next. `then` runs if it's paid, `otherwise` if not.
    ChooseCost {
        options: Vec<crate::effect::ResolutionCost>,
        then: Option<Box<Effect>>,
        otherwise: Option<Box<Effect>>,
    },
    /// Pay a cost or decline (rule 118.12): answer with `PayCost`.
    /// `then` runs if the cost is paid, `otherwise` if it isn't.
    PayCost {
        mana: ManaCost,
        life: i32,
        then: Option<Box<Effect>>,
        otherwise: Option<Box<Effect>>,
        /// Rule 701.67a: the cost is a waterbend cost: untapped artifacts
        /// and creatures the payer controls named in the payment
        /// (`AdditionalCost::Waterbend`) pay {1} each of its generic mana.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        waterbend: bool,
        /// Rule 118.12: the cost also exiles this many cards from the
        /// payer's graveyard, named in the payment (`AdditionalCost::Exile`,
        /// each a different card there).
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        exile_from_graveyard: u32,
        /// Rule 701.59a: the cost collects evidence N: cards from the
        /// payer's graveyard with total mana value N or greater, named in
        /// the payment as one `AdditionalCost::CollectEvidence` (the
        /// candidates are the cards there, apart from `exile`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        collect_evidence: Option<u32>,
        /// Rule 118.12: objects the cost also exiles, with nothing to
        /// choose ("exile it and collect evidence 4").
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        exile: Vec<ObjectId>,
        /// Rule 118.12: the cost also sacrifices `sacrifice_count` of these
        /// permanents ("pay {1} and sacrifice an artifact"), each named in
        /// the payment (`AdditionalCost::Sacrifice`); empty for a cost that
        /// sacrifices nothing.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        sacrifice: Vec<ObjectId>,
        /// Rule 701.21a: how many of `sacrifice` ("sacrifice three
        /// creatures and pay 3 life").
        #[serde(default = "one_play", skip_serializing_if = "is_one_play")]
        sacrifice_count: u32,
        /// Rules 118.1 / 118.12: what the payer does as the rest of the cost
        /// ("and have target opponent draw three cards"), after the parts
        /// the payment names.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        perform: Vec<Effect>,
        /// Rule 118.12: the cost also discards this many cards from the
        /// payer's hand ("pay {1} and discard a card"), each named in the
        /// payment (`AdditionalCost::Discard`).
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        discard: u32,
        /// Rules 107.1c / 107.3: the cost's X ("any amount of {R}") is paid
        /// only with mana of this color: the units named in the payment's
        /// `pool`, or all of that color in the pool; `None` for an X any mana
        /// pays.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_color: Option<crate::mana::Color>,
        /// Rule 118.12: the cost may be paid any number of times; the payment
        /// says how many (`Payment::times`, at least one: declining is no
        /// payment), and that many is X for what follows.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        any_number_of_times: bool,
        /// What the text calls the permanents of `sacrifice`, for the
        /// question's words.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        wanted: Option<Wanted>,
    },
}

fn is_zero_u32(n: &u32) -> bool {
    *n == 0
}

/// `PlayPermission::group_plays`'s serde default.
fn one_play() -> u32 {
    1
}

fn is_one_play(n: &u32) -> bool {
    *n == 1
}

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
    fn is_nothing(&self) -> bool {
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

/// What a `StaticAbility::MayPlay` allows for a particular card right now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaticPlay {
    pub cast_only: bool,
    /// "Without paying its mana cost" (118.9).
    pub free: bool,
    /// For "a land and a permanent spell of each permanent type" (rule
    /// 601.3, Muldrotha): the types this use may count as, not yet used
    /// with this permission this turn (a land: the land; a spell: its
    /// permanent types); the one played as is recorded on the source.
    /// Empty for any other permission.
    pub permanent_types: Vec<crate::card::CardType>,
    /// The permanent whose static ability allows it.
    pub source: Option<ObjectId>,
    /// Rules 601.3 / 118.8: additional costs a spell cast this way pays.
    pub additional_costs: Vec<crate::ability::Cost>,
    /// Rules 118.9 / 118.9b: a spell cast this way is cast by paying life
    /// equal to its mana value rather than its mana cost.
    pub life_for_mana_value: bool,
    /// Rules 614.1a / 400.7h: a spell cast this way that would be put into
    /// a graveyard is exiled instead.
    pub exiled_instead_of_graveyard: bool,
    /// Rules 601.2f / 118.7a: a spell cast this way costs this much less.
    pub less: u32,
    /// Rule 601.3: allowed once each turn ("once during each of your
    /// turns"): playing a card by it uses it up for the turn.
    pub once_each_turn: bool,
    /// Rule 113.1b: a permission a resolved effect gave the player rather
    /// than a permanent's: the timestamp of that effect, which ends as a
    /// card is played by it when it allows only one ("you may play a card
    /// ... this turn", 601.3).
    pub given_by: Option<u64>,
    /// Rule 601.3: a spell cast this way may be cast as though it had flash
    /// (`StaticAbility::CastThisWayAsThoughFlash`).
    pub as_though_flash: bool,
}

/// Rule 116.2c: a special action an effect lets `controller` take until end
/// of turn: pay `cost`, and `effect` happens at once (no stack), referring
/// to `targets` as the creating spell or ability did. With `stops`, it
/// stops the delayed triggered ability with that key from triggering
/// instead, and lasts as long as that ability waits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SpecialActionGrant {
    pub controller: PlayerId,
    pub source: ObjectId,
    pub source_name: String,
    pub cost: crate::mana::ManaCost,
    pub effect: crate::effect::Effect,
    pub targets: Vec<Option<Target>>,
    /// The key (`DelayedTrigger::key`) of the delayed triggered ability
    /// this action stops.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stops: Option<u64>,
    /// Costs besides mana ("sacrifice a permanent", "exile three cards
    /// from their graveyard"), paid as an ability's are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub costs: Vec<crate::ability::Cost>,
    /// The key (`ContinuousEffect::key`) of the continuous effects this
    /// action ends ("you may pay {W} to end this effect").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends: Option<u64>,
}

impl SpecialActionGrant {
    /// Whether it may still be taken: one that stops a delayed triggered
    /// ability lasts only while that ability waits, and one that ends an
    /// effect while that effect lasts (rule 116.2c: "for as long as the
    /// effect allows it").
    pub fn live(&self, s: &GameState) -> bool {
        self.stops
            .is_none_or(|k| s.delayed_triggers.iter().any(|d| d.key == Some(k)))
            && self
                .ends
                .is_none_or(|k| s.continuous_effects.iter().any(|e| e.key == Some(k)))
    }
}

/// Rule 603.10: a triggered ability that doesn't look back in time ("put
/// into a graveyard from anywhere"), whose event has happened. Whether it
/// triggers is decided once the group of simultaneous events (603.2c) is
/// over, by what's on the battlefield then: the permanent it's an ability
/// of, and no "creatures dying don't cause abilities to trigger" static
/// (700.4, `StaticAbility::DyingDoesntTrigger`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct HeldTrigger {
    /// The permanents whose static would stop it.
    pub unless: Vec<ObjectId>,
    /// The permanent it's an ability of, if it's one's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permanent: Option<ObjectId>,
    /// How many abilities had triggered before it and were waiting
    /// (`GameState::pending_triggers`): its place among them.
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub place: u32,
    /// The event that caused it.
    pub event: crate::event::GameEvent,
    pub held: HeldAbility,
}

/// The triggered ability a `HeldTrigger` holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[allow(clippy::large_enum_variant)]
pub enum HeldAbility {
    /// An ability of an object (rule 603.2).
    Ability {
        source: ObjectId,
        source_name: String,
        controller: PlayerId,
        ability: Box<crate::ability::TriggeredAbility>,
        index: Option<usize>,
        triggering: Option<Target>,
        triggering_player: Option<PlayerId>,
        event_amount: i32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        triggering_related: Option<Target>,
        /// Rule 603.2d: what makes it trigger an additional time
        /// (`PendingTrigger::doubled_by`).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        doubled_by: Vec<(ObjectId, u32)>,
    },
    /// A delayed triggered ability (rule 603.7), with what the event was
    /// about (the object, the player, the amount, the related object).
    Delayed {
        trigger: Box<DelayedTrigger>,
        triggering: Option<Target>,
        triggering_player: Option<PlayerId>,
        event_amount: i32,
        triggering_related: Option<Target>,
    },
}

/// Rule 603.7: a delayed triggered ability created by an effect, waiting
/// for the moment it triggers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DelayedTrigger {
    /// What the ability that created it had triggered on.
    #[serde(default, skip_serializing_if = "Roles::is_empty")]
    pub outer_roles: Roles,
    pub controller: PlayerId,
    pub source: ObjectId,
    /// Rules 400.7 / 603.7c: for one a resolving ability created, the object
    /// that ability's "this" was then, which its own "this" means as long
    /// as it stays that object; `None`: its source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_found: Option<ObjectId>,
    pub source_name: String,
    pub at: DelayedAt,
    /// The objects/players the effect refers to, fixed when it was created.
    pub targets: Vec<Target>,
    pub effect: Effect,
    /// Rule 603.7b: "this turn": the ability expires at cleanup if it
    /// hasn't triggered.
    pub this_turn: bool,
    /// Rule 107.3n: the X of the spell or ability that created it, which X
    /// in its text means.
    #[serde(default)]
    pub x: u32,
    /// Rules 603.7 / 603.3d: its own targets ("whenever you attack this
    /// turn, target creature you control gets ..."), chosen as it's put on
    /// the stack; they come before the objects it was created about.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub target_specs: Vec<TargetSpec>,
    /// The turn it was created on (for "on your next turn").
    #[serde(default)]
    pub created_turn: u32,
    /// Rule 701.27g: how many times its source had transformed when it was
    /// created (it transforms its source only if it hasn't since).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_transformations: Option<u32>,
    /// The spell or ability that created it, for display; `None` for one
    /// a rule made (blitz, rebound) and in saves from before it was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<EffectOrigin>,
    /// Rule 116.2c: the key a special action that stops it names
    /// (`SpecialActionGrant::stops`), when one does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<u64>,
}

impl DelayedAt {
    /// "For as long as [lasts], [trigger], ..." (rules 603.7b, 611.2b).
    pub fn whenever_for_as_long_as(
        trigger: crate::ability::Trigger,
        lasts: crate::effect::ForAsLongAs,
    ) -> DelayedAt {
        DelayedAt::WheneverForAsLongAs {
            trigger: Box::new(trigger),
            lasts: Box::new(lasts),
            duration: None,
        }
    }
}

/// Rule 610.3: cards an effect exiled until the next event `until` matches,
/// as the effect's source and controller see it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ExiledUntil {
    pub cards: Vec<ObjectId>,
    pub until: crate::event::EventFilter,
    pub source: ObjectId,
    pub controller: PlayerId,
}

/// Rule 601.3 / 305.1: an effect letting `player` play `card` from the
/// zone it is in now.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PlayPermission {
    pub player: PlayerId,
    pub card: ObjectId,
    /// The object whose effect gave the permission, for durations tied to
    /// it (`PlayUntil::WhileYouControlSource`, `UntilSourceExilesAnother`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<ObjectId>,
    pub until: crate::effect::PlayUntil,
    /// The turn it was granted on (for "until the end of your next turn").
    pub granted_on_turn: u32,
    /// The controller of the effect that gave it, whose next turn ends
    /// `PlayUntil::YourNextTurn` and whose next end step ends
    /// `PlayUntil::YourNextEndStep`, and during whose next turn
    /// `PlayUntil::DuringYourNextTurn` is (`None`: the player who may play it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granted_by: Option<PlayerId>,
    /// "Without paying its mana cost."
    pub free: bool,
    /// "Cast" rather than "play": lands can't be played this way.
    pub cast_only: bool,
    /// Rules 609.4b / 400.7h: mana of any type can be spent to cast the
    /// spell this card becomes.
    #[serde(default)]
    pub any_mana: bool,
    /// Rule 609.4b: "you may spend mana as though it were mana of any color
    /// to cast that spell" (not for {C}, 107.4c).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_color: bool,
    /// Rule 609.4b: "you may spend colorless mana as though it were mana of
    /// any color to cast that spell".
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub colorless_as_any_color: bool,
    /// Rules 601.2f / 400.7h: the spell this card becomes costs this much
    /// more generic mana.
    #[serde(default)]
    pub extra_generic: u32,
    /// Rules 118.8 / 601.2f / 400.7h: the spell this card becomes costs
    /// this mana in addition to its other costs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra_mana: Option<crate::mana::ManaCost>,
    /// Rules 601.2c / 601.2f: `extra_generic` applies only unless one of
    /// the spell's chosen targets is an object matching this (for
    /// `player`, with `source` as "this").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra_generic_unless_targets: Option<crate::target::ObjectFilter>,
    /// Rules 614.1c / 400.7i: the land this card becomes enters tapped.
    #[serde(default)]
    pub lands_enter_tapped: bool,
    /// Rules 614.1c / 400.7h-i: the permanent this card becomes (a land
    /// played, or a permanent spell cast, this way) enters tapped.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub permanents_enter_tapped: bool,
    /// Rules 614.1a / 400.7h: "if that spell would be put into a
    /// graveyard, exile it instead", for the spell the card becomes.
    #[serde(default)]
    pub exiled_instead_of_graveyard: bool,
    /// Rules 118.9 / 118.9b: a spell cast this way is cast by paying life
    /// equal to its mana value rather than its mana cost.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub life_for_mana_value: bool,
    /// Rules 118.9b / 701.67a: a spell cast this way is cast by waterbending
    /// {X}, X its mana value, rather than paying its mana cost.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub waterbend_for_mana_value: bool,
    /// Rule 601.3: the permission applies only while this holds (for
    /// `player`, with `source` as "this").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<crate::effect::Condition>,
    /// Permissions granted together to play N cards among several ("you
    /// may play a card exiled with [this]", "up to two of those cards",
    /// `PlayTerms::up_to`) share a group: playing one of the cards ends its
    /// own, and playing the Nth ends them all (rule 601.3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<u64>,
    /// With a `group`: how many of its cards may still be played (saved
    /// before "up to N": one).
    #[serde(default = "one_play", skip_serializing_if = "is_one_play")]
    pub group_plays: u32,
    /// "If the resulting spell's mana value is N or less" (rule 701.57a,
    /// discover): the spell cast this way, as proposed (601.2b-c: the face
    /// or inset spell chosen, X included), has mana value at most this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spell_max_mana_value: Option<u32>,
    /// Rules 601.2f / 118.7a: "that copy costs {N} less to cast": the spell
    /// this card becomes costs this much less generic mana.
    #[serde(default, skip_serializing_if = "crate::effect::is_zero")]
    pub generic_reduction: u32,
    /// Rules 614.1a / 400.7h: "if that spell would be put into a
    /// graveyard, put it on the bottom of its owner's library instead", for
    /// the spell the card becomes.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub library_bottom_instead_of_graveyard: bool,
    /// Rule 601.3: only a spell matching this may be cast this way, judged
    /// as proposed ("an instant or sorcery spell from among them").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spells: Option<crate::target::ObjectFilter>,
    /// "For each nonland card type, you may cast a spell of that type from
    /// among them" (rule 601.3; `PlayTerms::one_of_each_type`): the types no
    /// spell was cast as yet, shared by the permissions of its `group`. The
    /// spell, as proposed, counts as one of them. Empty: no such limit (the
    /// group's last use ends its permissions).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub one_of_each_type: Vec<crate::card::CardType>,
    /// Rule 608.2g: the card may be cast only now, by the effect that is
    /// resolving. While that asks, this and no other permission for the card
    /// applies, and it ends with the answer.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub while_resolving: bool,
}

impl PlayPermission {
    /// Rule 601.3: the types a spell with the characteristics `def` may be
    /// cast as by this permission, when it's for one spell of each type.
    pub(crate) fn types_castable_as(&self, def: &CardDefinition) -> Vec<crate::card::CardType> {
        let mut types = self.one_of_each_type.clone();
        types.retain(|t| def.types.contains(t));
        types
    }
}

impl StaticPlay {
    /// Whether it only lets the card be played: without a limit, costs or
    /// anything else that comes with it.
    pub(crate) fn has_no_terms(&self) -> bool {
        !self.free
            && self.permanent_types.is_empty()
            && self.additional_costs.is_empty()
            && !self.life_for_mana_value
            && !self.exiled_instead_of_graveyard
            && self.less == 0
            && !self.once_each_turn
            && !self.as_though_flash
    }
}

impl PlayPermission {
    /// Whether it only lets the card be played, with no terms and shared
    /// with no other card.
    pub(crate) fn has_no_terms(&self) -> bool {
        *self
            == PlayPermission {
                player: self.player,
                card: self.card,
                source: self.source,
                until: self.until,
                granted_on_turn: self.granted_on_turn,
                granted_by: self.granted_by,
                free: false,
                cast_only: self.cast_only,
                any_mana: false,
                any_color: false,
                colorless_as_any_color: false,
                extra_generic: 0,
                extra_mana: None,
                extra_generic_unless_targets: None,
                lands_enter_tapped: false,
                permanents_enter_tapped: false,
                exiled_instead_of_graveyard: false,
                life_for_mana_value: false,
                waterbend_for_mana_value: false,
                condition: self.condition.clone(),
                group: None,
                group_plays: self.group_plays,
                spell_max_mana_value: None,
                generic_reduction: 0,
                one_of_each_type: vec![],
                library_bottom_instead_of_graveyard: false,
                spells: None,
                while_resolving: false,
            }
    }

    /// Rule 611.2a: whether it has begun ("during your next turn, you may
    /// play that card" lets nobody play it before that turn). Once it ends,
    /// it's no longer in `GameState::play_permissions`.
    pub(crate) fn has_begun(&self, s: &GameState) -> bool {
        self.until != crate::effect::PlayUntil::DuringYourNextTurn
            || (s.turn.active_player == self.granted_by.unwrap_or(self.player)
                && s.turn.number > self.granted_on_turn)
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
pub enum DelayedAt {
    /// "At the beginning of the next end step".
    NextEndStep,
    /// "At end of combat" (rule 511.2: as the end of combat step begins).
    EndOfCombat,
    /// "At the beginning of the next turn's upkeep".
    NextUpkeep,
    /// "For as long as [duration], whenever / at the beginning of each
    /// [trigger], ..." (rules 603.7b, 611.2b): it triggers each time until
    /// the duration ends, then it's gone. `duration` is `lasts` fixed as
    /// it's created (`None` in a card's text). Written with
    /// `DelayedAt::whenever_for_as_long_as(..)`.
    WheneverForAsLongAs {
        trigger: Box<crate::ability::Trigger>,
        lasts: Box<crate::effect::ForAsLongAs>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<Duration>,
    },
    /// "At the beginning of the next cleanup step" (rule 514.3a).
    NextCleanup,
    /// "When you lose control of [the object target at `target`]" (rule
    /// 603.10d: looks back in time).
    LoseControl { target: usize },
    /// "When you lose control of this [source]" (rules 603.7e: the source
    /// of a delayed trigger an ability creates is that ability's source;
    /// 603.10d: looks back in time): its controller stops controlling the
    /// source, by a control change or its leaving the battlefield.
    LoseControlOfSource,
    /// "When you next cast [filter] spell this turn": the spell is
    /// `Objects::Triggering` and its caster `PlayerRef::Triggering` for the
    /// effect.
    YouNextCast(crate::target::ObjectFilter),
    /// "Until end of turn, whenever [you tap / a player taps] [filter] for
    /// mana" (rule 603.7b: with a stated duration it triggers each time
    /// until then; 605.1b, 605.4a: a triggered mana ability, resolving at
    /// once): for the effect, the permanent is `Objects::Triggering` and the
    /// player who tapped it ("that player adds ...") `PlayerRef::Triggering`.
    /// (Saved as `YouTapForManaThisTurn` with the filter alone before it
    /// said who.)
    #[serde(alias = "YouTapForManaThisTurn")]
    TapsForManaThisTurn(#[serde(deserialize_with = "taps_or_filter")] TapsForMana),
    /// "When [it] dies / is put into exile" (leaves-the-battlefield, rule
    /// 603.6c), it being a target or the object just moved or created
    /// (`Objects::LastMoved`): for the effect, `Objects::Triggering`, and
    /// that same target, is the object it became in its new zone, which is
    /// only found there (603.6c, 603.7c).
    LeavesBattlefield {
        #[serde(deserialize_with = "crate::effect::object_or_saved_target")]
        target: crate::effect::Objects,
        to_graveyard: bool,
        to_exile: bool,
        /// "When [it] leaves the battlefield" (rule 603.6c): any other zone
        /// too (a hand, a library; a token, which then ceases to exist,
        /// 111.7).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        elsewhere: bool,
    },
    /// "Until your next turn, whenever [trigger], ..." (rule 603.7b: a delayed
    /// triggered ability with a stated duration triggers each time its event
    /// happens until then): it ends as its controller's next turn begins. The
    /// trigger is matched like a triggered ability of the source, and names
    /// what it's about the same way; its own targets are followed by the
    /// creating spell's or ability's, then the objects its previous
    /// instruction moved (603.7c).
    WheneverUntilYourNextTurn(Box<crate::ability::Trigger>),
    /// "Until the end of your next turn, whenever [trigger], ..." (rule
    /// 603.7b: a delayed triggered ability with a stated duration triggers
    /// each time its event happens until then): it ends in the cleanup step
    /// (514.2, 611.2a) of its controller's first turn after the one it was
    /// created in. Matched like `WheneverUntilYourNextTurn`.
    WheneverUntilEndOfYourNextTurn(Box<crate::ability::Trigger>),
    /// "[Whenever / at the beginning of ...] for the rest of the game"
    /// (rule 603.7b: a delayed triggered ability with a stated duration
    /// triggers each time its event happens until then): it never ends, and
    /// keeps the objects it was created about (603.7c).
    WheneverForRestOfGame(Box<crate::ability::Trigger>),
    /// "At the beginning of your next main phase" / "the next time
    /// [event]" (rule 603.7b: it triggers only once, the next time its event
    /// happens): the first event matching the trigger.
    NextTime(Box<crate::ability::Trigger>),
    /// "[Whenever ...] this turn" (rule 603.7b: a delayed triggered ability
    /// with a stated duration triggers each time its event happens until
    /// then): it ends in the cleanup step. Matched like
    /// `WheneverUntilYourNextTurn`.
    WheneverThisTurn(Box<crate::ability::Trigger>),
    /// "At the beginning of the end step on your next turn" (rule 603.7a):
    /// the first end step of a turn of its controller after the one it was
    /// created on.
    EndStepOfYourNextTurn,
    /// "At the beginning of that turn's end step" about an extra turn
    /// (rules 500.7, 603.7a): the end step of that extra turn only (its
    /// `ExtraTurn::id`). Written `None`: the extra turn the resolving spell
    /// or ability created most recently, fixed as the delayed trigger is
    /// created (603.7c).
    EndStepOfExtraTurn(Option<u64>),
    /// "At the beginning of that combat" about an additional combat phase
    /// (rules 500.8, 603.7a): the beginning of combat step of that phase
    /// only (its `TurnState::extra_combat_ids` entry). Written `None`: the
    /// combat phase the resolving spell or ability created most recently,
    /// fixed as the delayed trigger is created (603.7c).
    BeginningOfAddedCombat(Option<u64>),
    /// "At the beginning of [player]'s next end step" (rule 603.7a): the
    /// first end step of a turn of that player that begins after it was
    /// created (this turn's, if it's that player's turn and its end step
    /// hasn't begun). The player is fixed as the delayed trigger is created
    /// (603.7c: "that player", e.g. `PlayerRef::OwnerOfTarget(0)`), and
    /// saved as `PlayerRef::Specific`; with no such player, none is created.
    NextEndStepOf(crate::effect::PlayerRef),
    /// "At the beginning of [step] on your next turn" (rule 603.7a): that
    /// step of the first turn of its controller after the one it was
    /// created on (not an additional one this turn: "the declare attackers
    /// step on your next turn").
    StepOfYourNextTurn(crate::turn::Step),
    /// "At the beginning of [step] of [that player]'s next turn" (rule
    /// 603.7a): that step of the first turn of that player after the one it
    /// was created on ("the end step of that player's next turn", unlike
    /// "that player's next end step", `NextEndStepOf`). The player is fixed
    /// as it's created (603.7c), as for `NextEndStepOf`.
    StepOfNextTurnOf(crate::turn::Step, crate::effect::PlayerRef),
}

/// Who taps what for mana (`DelayedAt::TapsForManaThisTurn`).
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
pub struct TapsForMana {
    /// Who taps it, relative to the delayed ability's controller; a target
    /// player is fixed as it's created (rule 603.7c).
    pub who: crate::ability::Who,
    /// The permanent, judged as it's tapped (one that wasn't there when
    /// the delayed ability was created too).
    pub what: crate::target::ObjectFilter,
}

/// Reads a saved `DelayedAt::TapsForManaThisTurn`: today's form, or the
/// filter alone ("whenever you tap ...").
fn taps_or_filter<'de, D: serde::Deserializer<'de>>(d: D) -> Result<TapsForMana, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Now(TapsForMana),
        Before(crate::target::ObjectFilter),
    }
    Ok(match Saved::deserialize(d)? {
        Saved::Now(t) => t,
        Saved::Before(what) => TapsForMana {
            who: crate::ability::Who::You,
            what,
        },
    })
}

/// Rule 508.4: an instruction putting permanents onto the battlefield
/// attacking ("put it onto the battlefield tapped and attacking", "create a
/// tapped and attacking token"): the creatures it puts there enter
/// attacking, so "whenever a creature enters attacking" sees them (603.6a).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct EnteringAttacking {
    /// What they attack when the effect says ("attacking that player", the
    /// same as the returned creature); `None`: each one's controller
    /// chooses as it enters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<crate::object::AttackTarget>,
    /// "Attacking [this player] or a planeswalker they control": each one's
    /// controller chooses among those only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<PlayerId>,
    /// The creatures that entered attacking while their controller had more
    /// than one thing to choose from: they entered attacking the first, and
    /// the choice is asked right after the instruction
    /// (`EffectChoice::AttackTarget`), before anything is put on the stack.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub to_choose: Vec<ObjectId>,
}

/// A permanent that entered the battlefield but is waiting for an "as this
/// enters, choose ..." decision (rule 614.12a) before its entry completes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct EnteringChoice {
    pub object: ObjectId,
    /// The opponent whose hand is looked at, once chosen.
    pub looked_at: Option<PlayerId>,
    /// "You may pay N life; if you don't, it enters tapped": whether life
    /// was paid, once decided.
    #[serde(default)]
    pub life_paid: Option<bool>,
    /// "You may have this enter as a copy": whether that was decided.
    #[serde(default)]
    pub copy_decided: bool,
    /// Rule 303.4f: an Aura entering other than by resolving as an Aura
    /// spell still has to have what it enchants chosen.
    #[serde(default)]
    pub choose_enchanted: bool,
    /// Rule 614.13: whether its "as this enters, exile ..." was done.
    #[serde(default)]
    pub exile_decided: bool,
    /// Rule 614.12a: whether its "as this enters, choose a [object]" was
    /// made.
    #[serde(default)]
    pub object_chosen: bool,
    /// Rule 701.4a: "you may behold a [quality]; if you don't, it enters
    /// tapped": whether it was beheld, once decided.
    #[serde(default)]
    pub beheld: Option<bool>,
    /// "You may have this enter tapped": whether that was decided.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tapped_decided: bool,
    /// Rule 702.82a: how many permanents its devour abilities sacrificed,
    /// once decided.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub devoured: Option<u32>,
    /// Rule 702.82a: the permanents chosen for its devour ability, held
    /// until every devour choice of the permanents entering with it is
    /// made: all creatures devoured this way are sacrificed at the same
    /// time (rulings; `mechanics::devour`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub devouring: Vec<ObjectId>,
    /// Rules 702.38a-b: how many cards were revealed for each amplify
    /// instance so far.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub amplified: Vec<u32>,
    /// Rule 614.1a: it has no `StaticAbility::EntersOnlyIf`, or what that
    /// asks for was done.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub may_enter: bool,
    /// The event of it leaving the zone it was in for the battlefield, while
    /// it might still not enter (`mechanics::enters_only_if`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_event: Option<Box<crate::event::GameEvent>>,
    /// Rules 400.7 / 404.2: while it might still not enter, the cards of the
    /// zone it was in, in that zone's order, as it was before the cards
    /// entering with it left: it stays in its place among them.
    #[serde(
        default,
        alias = "graveyard_was",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub zone_was: Vec<ObjectId>,
    /// Rules 702.136a-b: each riot instance's answer so far (`true`: the
    /// additional +1/+1 counter; `false`: haste).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub riots: Vec<bool>,
    /// Rule 702.104a: each tribute instance's answer so far, by the
    /// opponent asked: `Some(player)` paid it (that player puts the
    /// counters), `None` didn't; with the number of counters.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tributes: Vec<(Option<PlayerId>, u32)>,
    /// Rule 702.98a: each unleash instance's answer so far (`true`: the
    /// additional +1/+1 counter).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unleashes: Vec<bool>,
    /// Rules 614.1c / 614.12: the kinds of counter chosen so far for its
    /// `StaticAbility::EntersWithCounterChoice` (one of each).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chosen_counters: Vec<crate::object::CounterKind>,
    /// Rule 614.12a: "as this enters" choices that couldn't be made (no
    /// card of the kind was revealed), so nothing was chosen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub no_choice: Vec<crate::ability::EnterChoiceKind>,
    /// Rules 303.4f / 614.12a: the permanents that entered the battlefield
    /// at the same time as it. Its "as this enters" choices are made as it
    /// enters, before those are on the battlefield, so they aren't among
    /// them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entered_with: Vec<ObjectId>,
    /// Rule 508.4: what it attacks, once chosen, when it enters attacking
    /// with more than one thing to attack (`EnterChoiceKind::AttackTarget`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_target: Option<crate::object::AttackTarget>,
    /// Rule 708.11: not entering but being turned face up by this player:
    /// only its "as this enters or is turned face up" choices
    /// (`StaticAbility::AlsoAsTurnedFaceUp`) are made, and then its turning
    /// face up finishes (its "as turned face up" effects, then
    /// `GameEvent::TurnedFaceUp`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turning_face_up: Option<PlayerId>,
    /// Rule 708.11: its `AlsoAsTurnedFaceUp(AsEntersBecomes)` choice was
    /// made in this pass (the ability stays, to apply again the next time
    /// it's turned face up).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub becomes_chosen: bool,
    /// Rules 614.1c / 707.9e: the copy effect it enters with has it enter
    /// tapped. A later copy effect's takes its place.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub copy_enters_tapped: bool,
    /// Rules 122.6a / 707.9e: the additional counters that copy effect has
    /// it enter with. A later copy effect's take their place.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub copy_enters_with: Vec<(crate::object::CounterKind, u32)>,
}

/// A resolution that stopped for a player's choice (rule 608.2d) and will
/// continue with `remaining` once the choice is made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PausedResolution {
    pub ctx: ResolutionContext,
    pub remaining: Vec<Effect>,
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
pub enum Duration {
    UntilEndOfTurn,
    /// "Until end of combat": ends as the combat phase ends (rules 500.5a,
    /// 511.2), not as the end of combat step begins.
    UntilEndOfCombat,
    /// For the rest of the resolution that created it: "the damage can't be
    /// prevented" (rule 615.12) for the damage this spell or ability deals
    /// as it resolves, not other damage its source deals later.
    UntilResolved,
    /// Lasts as long as the affected object stays where it is (rule 611.2a).
    Permanent,
    /// Lasts while this Aura or Equipment stays attached (rule 611.2a).
    WhileAttached(ObjectId),
    /// "Until your next turn": ends as this player's next turn begins
    /// (rules 611.2a, 500.4).
    UntilYourNextTurn(PlayerId),
    /// "Until [this card] is cast" (rule 611.2a): ends as that object is
    /// cast (rule 601.2a: it moves to the stack); while the affected
    /// objects exist otherwise.
    UntilCast(ObjectId),
    /// "Until the end of your next turn" (rule 611.2a): ends in the cleanup
    /// step (514.2) of `player`'s first turn after turn number `turn`.
    UntilEndOfYourNextTurn {
        player: PlayerId,
        turn: u32,
    },
    /// "For as long as [object] remains on the battlefield" (rule 611.2b):
    /// ends as it leaves (400.7).
    WhileOnBattlefield(ObjectId),
    /// "Until [this permanent] is turned face down" (rules 611.2b, 708.2):
    /// ends as it's turned face down or leaves the battlefield (400.7).
    UntilTurnedFaceDown(ObjectId),
    /// "For as long as [player] controls [object]" (rule 611.2b): ends as
    /// it leaves the battlefield or another player gains control of it.
    WhileControlledBy {
        object: ObjectId,
        player: PlayerId,
    },
    /// "For as long as [player] is the monarch" (rules 611.2b, 726.1).
    WhileMonarch(PlayerId),
    /// "For as long as [object] is [filter]" (rule 611.2b): while `object`
    /// exists where it is (400.7) and matches `filter` now, judged for
    /// `controller` with `source` as "this".
    WhileMatches {
        object: ObjectId,
        filter: crate::target::ObjectFilter,
        controller: PlayerId,
        source: ObjectId,
        /// "Until end of turn, for as long as [...]" (rule 611.2a): it ends
        /// with the turn too (514.2).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        this_turn: bool,
    },
    /// Through the next untap step of `player` (rules 502.3, 611.2a: "doesn't
    /// untap during [that player's] next untap step"): it ends as that step
    /// ends. With `None`, of each affected object's controller: an object
    /// stops being affected as the untap step of the player controlling it
    /// then ends.
    ThroughNextUntapStep(Option<PlayerId>),
    /// Through the next `steps` untap steps of `player` (rules 502.3, 611.2a:
    /// "doesn't untap during its controller's next two untap steps"); `None`
    /// as for `ThroughNextUntapStep`, each affected object counting the untap
    /// steps of whoever controls it then. A skipped step isn't counted
    /// (614.10a).
    ThroughNextUntapSteps {
        player: Option<PlayerId>,
        steps: u32,
    },
    /// Until the next untap step of `player` begins (rule 611.2a); `None`
    /// per affected object, as for `ThroughNextUntapStep`.
    UntilNextUntapStep(Option<PlayerId>),
    /// "Until your next upkeep" (rule 611.2a): until `player`'s next upkeep
    /// step begins.
    UntilNextUpkeep(PlayerId),
    /// "Until the next end step" (rules 611.2a, 513.1): until the next end
    /// step begins.
    UntilNextEndStep,
    /// "During [player]'s next turn" (rule 611.2a): in effect only during
    /// `player`'s first turn after turn number `turn`, ending as the turn
    /// after it begins (724.1).
    DuringNextTurn {
        player: PlayerId,
        turn: u32,
    },
    /// "Until the end of your next upkeep" (rule 611.2a): ends as the first
    /// upkeep step of `player` that begins after the effect was created ends
    /// (`began`, once it has begun). A skipped upkeep (500.11) doesn't begin.
    ThroughNextUpkeep {
        player: PlayerId,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        began: bool,
    },
    /// "This turn and next turn" (rule 611.2a): ends in the cleanup step
    /// (514.2) of the first turn, whoever's it is, after turn number `turn`.
    UntilEndOfNextTurn {
        turn: u32,
    },
    /// "Until a player casts [a creature spell]" (rule 611.2a): ends as such
    /// a spell becomes cast (601.2i), `spells` judged for `controller` with
    /// `source` as "this".
    UntilASpellIsCast {
        spells: crate::target::ObjectFilter,
        controller: PlayerId,
        source: ObjectId,
    },
    /// "During [player]'s next combat phase" (rules 611.2a, 500.8: a turn
    /// may have several combat phases, and only the first to begin counts):
    /// in effect once a combat phase of `player`'s turn begins after the
    /// effect was created (`began`), ending as that combat phase ends
    /// (511.2). A skipped combat phase (500.11) doesn't begin.
    ThroughNextCombatPhase {
        player: PlayerId,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        began: bool,
    },
    /// "[During] that combat", of an additional combat phase (rules 611.2a,
    /// 500.8; its `TurnState::extra_combat_ids` entry): in effect once that
    /// phase begins (`began`), ending as it ends (511.2), or in the cleanup
    /// step if it never began.
    ThroughAddedCombatPhase {
        id: u64,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        began: bool,
    },
    /// "While that spell is resolving" (rules 611.2a, 608): in effect once
    /// `spell` begins to resolve (`began`), ending as it leaves the stack.
    WhileResolving {
        spell: ObjectId,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        began: bool,
    },
}

impl Duration {
    /// Whether an effect with this duration applies now: all do, except a
    /// "during [player]'s next turn" one before that turn, a "during
    /// [player]'s next combat phase" or "that combat" one before that phase
    /// and a "while that spell is resolving" one before it resolves (rule
    /// 611.2a).
    pub fn in_effect(&self, s: &GameState) -> bool {
        match self {
            Duration::DuringNextTurn { player, turn } => {
                s.turn.active_player == *player && s.turn.number > *turn
            }
            Duration::ThroughNextCombatPhase { began, .. }
            | Duration::ThroughAddedCombatPhase { began, .. }
            | Duration::WhileResolving { began, .. } => *began,
            _ => true,
        }
    }
}

/// What a regeneration shield does as it's used up (rules 614.8, 701.19a):
/// `then`, for the effect that created the shield.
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
pub struct RegenerationThen {
    pub controller: PlayerId,
    pub source: ObjectId,
    /// The targets of the spell or ability that created it.
    pub targets: Vec<Option<Target>>,
    pub then: Box<Effect>,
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
pub enum ContinuousEffectKind {
    /// Layer 7c (rule 613.4c).
    ModifyPowerToughness { power: i32, toughness: i32 },
    /// "Switch its power and toughness" (layer 7d, rule 613.4d).
    SwitchPowerToughness,
    /// A prevention shield from a resolved spell or ability (rules 615.7-
    /// 615.9), protecting a player (or else the affected objects).
    PreventionShield(PreventionShield),
    /// A regeneration shield (rules 701.19a, 614.8): the next time the
    /// permanent would be destroyed this turn, instead remove all damage
    /// marked on it, tap it and remove it from combat.
    RegenerationShield,
    /// A regeneration shield that does something more as it's used up
    /// (rule 614.8; `Effect::RegenerateThen`).
    RegenerationShieldThen(RegenerationThen),
    /// `player` gained control of the affected objects (rule 613.1b;
    /// `engine::control`): they control them while no later one applies.
    ControlChange {
        // (`previous` in older saves: `control::update_older_save`.)
        #[serde(alias = "previous")]
        player: PlayerId,
    },
    /// The object gained an ability until end of turn (613.1f).
    GainAbility(Box<Ability>),
    /// Rules 113.1b / 611.2c / 613.10-613.11: a player has the abilities of
    /// `holder`, which stands for them in the command zone, as an emblem
    /// does (`zones::grant_player_abilities`), and goes as this effect ends.
    /// So what reads emblems' abilities reads these. The affected objects
    /// are those they're about ("target creature can't block this turn":
    /// `SourceRelation::WhatItsAbout`); none for what's true of the game or
    /// the player.
    PlayerAbilities { holder: ObjectId },
    /// A text-changing effect (rule 612.1, layer 3): `from` becomes `to`.
    ChangeText {
        from: crate::effect::TextWord,
        to: crate::effect::TextWord,
    },
    /// A text-changing effect (rules 612.5, 701.12h, layer 3): its rules
    /// text is replaced with this, what another permanent's was as their
    /// text boxes were exchanged (`Effect::ExchangeTextBoxes`).
    RulesText {
        abilities: crate::shared::Shared<Vec<Ability>>,
        /// Rule 207.5: circled colors are part of the rules text.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        circled_colors: Vec<crate::mana::Color>,
    },
    /// Type-, color-, ability- and P/T-setting changes (rule 613).
    Characteristics(crate::effect::CharacteristicChanges),
    /// Rules 608.2n / 614.1a: as this instant or sorcery spell finishes
    /// resolving, its card is exiled with these counters instead of being
    /// put into its owner's graveyard (`Effect::ExileAsItResolves`).
    ExileAsItResolves {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        counters: Vec<(crate::object::CounterKind, u32)>,
        /// Rule 702.170c: the card becomes plotted in exile.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        plotted: bool,
        /// "If you do, [effect]": done by this player once the card is
        /// exiled this way, the card as `Objects::LastMoved`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        if_you_do: Option<(PlayerId, Box<crate::effect::Effect>)>,
        /// "You may exile it instead": the player who may.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        may: Option<PlayerId>,
    },
    /// "Becomes a copy of ... until end of turn" (rules 707.2, 613.2a): the
    /// copiable values the permanent had before (`card` and
    /// `original_card`), which it has again as the effect ends (514.2),
    /// unless a later copy effect applies. One that lasts is recorded only
    /// over one that ends.
    CopyEnds {
        card: Box<crate::card::CardDefinition>,
        original: Option<Box<crate::card::CardDefinition>>,
        /// Rule 607.5a: the choices it had made, which its copied
        /// abilities don't use.
        #[serde(default, skip_serializing_if = "crate::object::LinkedChoices::is_none")]
        choices: Box<crate::object::LinkedChoices>,
        /// Rule 731.2a: for a merged permanent that was a copy already, how
        /// many of its components that copy effect applies to (`card` is
        /// what it gives them); 0 otherwise.
        #[serde(default, skip_serializing_if = "crate::event::is_zero_usize")]
        components: usize,
    },
}

/// Rules 615.5 / 615.7-615.9 / 614.9: "prevent [all / the next [N]] damage
/// that would be dealt to [players and permanents] this turn [by the chosen
/// source]", or "... is dealt to [recipient] instead" (a
/// `crate::effect::DamageShield` as it was created).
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
pub struct PreventionShield {
    /// The protected players.
    #[serde(default)]
    pub players: Vec<PlayerId>,
    /// The protected permanents (rule 400.7: these objects only).
    #[serde(default)]
    pub objects: Vec<ObjectId>,
    /// Only damage from this source (609.7: a source of a player's choice).
    pub source: Option<ObjectId>,
    /// Rule 615.9: the source must still have these properties as it would
    /// deal the damage, judged for `controller` with `origin` as "this";
    /// otherwise the damage isn't prevented and the shield isn't used up.
    pub recheck: Option<crate::target::ObjectFilter>,
    pub controller: PlayerId,
    /// The object whose spell or ability created the shield ("this" in its
    /// additional effect), as it was then.
    #[serde(default)]
    pub origin: Option<ObjectId>,
    /// That spell's or ability's targets, for its additional effect.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<Option<crate::target::Target>>,
    /// Only combat (`Some(true)`) or noncombat damage.
    #[serde(default)]
    pub combat: Option<bool>,
    /// Rule 615.8: only the next instance of damage; then the shield ends.
    pub next_only: bool,
    /// Rule 615.7: "the next N damage": how much is still prevented (the
    /// shield ends at 0); `None` for all of it.
    #[serde(default)]
    pub amount: Option<u32>,
    /// What it does to the damage.
    #[serde(default)]
    pub action: crate::effect::ShieldAction,
    /// Rule 614.9: for `ShieldAction::RedirectTo`, the recipient determined
    /// as the shield was created.
    #[serde(default)]
    pub redirect_to: Option<crate::target::Target>,
    /// Rule 615.5: an additional effect right after the prevention, with the
    /// damage prevented as `Amount::EventAmount`.
    pub then: Option<Box<crate::effect::Effect>>,
    /// Rules 615.8 / 120.3: it applies to damage dealt to anything (the
    /// source's damage, wherever it goes), not only to `players` and
    /// `objects`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_recipient: bool,
    /// Rule 611.2c: it also protects the permanents matching any of these
    /// filters as the damage would be dealt (judged for `controller` with
    /// `origin` as "this"), ones that arrive later included: "prevent all
    /// damage that would be dealt to [permanents] this turn" changes no
    /// characteristics, so its set isn't fixed as it begins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub matching: Vec<crate::target::ObjectFilter>,
}

/// Rules 616.1 / 616.1e: an order of replacement and prevention effects
/// the engine chose for a player during the `apply` call that returned this
/// state, where a different order would have given a different outcome.
///
/// Contract for clients:
/// - The player could have chosen the order (the affected player, or the
///   affected object's controller); the engine took no input and applied
///   its default: the effect with the earliest timestamp first (rule
///   613.7), after those the rules put first (616.1a-c).
/// - Only choices whose order matters are listed: another order of the
///   effects in `effects` (the later choices of the same event left at the
///   default) would have changed the event (how many counters, tokens,
///   damage or life, where the object goes, ...), or the engine couldn't
///   tell because an effect does more than change the event (a prevention
///   shield used up, an effect performed instead) and more than one could
///   have been applied first.
/// - `index` numbers the choices of one `apply` call from 0, in the order
///   they were made. To use another order, send the same action again
///   from the previous state (the one this state came from) wrapped with
///   `GameAction::WithReplacementOrder`, giving for this `index` the
///   positions in `effects` in the wanted order. The engine then follows
///   that order at this choice and its default everywhere else.
/// - After such a redo, everything after the overridden choice may play
///   out differently: later choices may appear, vanish or be renumbered,
///   so re-read `replacement_choices` from the new result. An override for
///   an index that isn't a choice of that `apply` call, or whose order
///   isn't a permutation of the choice's positions, is refused
///   (`InvalidAction::InvalidReplacementOrder`).
/// - The list is emptied by every `apply` call.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ReplacementChoice {
    /// Which choice this is within the `apply` call, from 0.
    pub index: usize,
    /// Who chooses the order (rule 616.1).
    pub player: PlayerId,
    /// The object or player the event affects.
    pub affected: Target,
    /// What the event is as the choice is made (before these effects, after
    /// any applied to it earlier), for display ("3 damage from Lightning
    /// Bolt to Player 2"): `queries::replacement_choice_text`. A state saved when it was
    /// plain text reads it as text shown as it is.
    pub event: crate::i18n::Message,
    /// The effects that could be applied at this point, in the engine's
    /// default order. `WithReplacementOrder` refers to them by position in
    /// this list.
    pub effects: Vec<ReplacementEffectRef>,
    /// The order they were applied in, as positions in `effects`
    /// (`0, 1, 2, ...` when the default was used). An effect that stopped
    /// applying before its turn (rule 616.1f) is skipped.
    pub order: Vec<usize>,
}

/// One replacement or prevention effect in a `ReplacementChoice`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ReplacementEffectRef {
    /// The object whose ability or counters create the effect, if any (a
    /// `None` is an effect of a resolved spell or ability, or a game rule).
    pub source: Option<ObjectId>,
    /// Which of the source's abilities (an index into
    /// `GameState::abilities_of`), when the effect is a static ability.
    pub ability: Option<usize>,
    /// A short description, usually the source's name
    /// (`queries::replacement_choice_text`).
    pub description: crate::i18n::Message,
}

/// A continuous effect created by a resolved spell or ability (rule 611.2).
/// Effects from static abilities are computed on the fly instead.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ContinuousEffect {
    pub kind: ContinuousEffectKind,
    pub affected: Vec<ObjectId>,
    pub duration: Duration,
    pub timestamp: u64,
    /// The spell or ability that created it, for display; `None` for one
    /// made outside a resolution and in saves from before it was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<EffectOrigin>,
    /// Rule 116.2c: names the effects one special action ends together
    /// (`SpecialActionGrant::ends`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<u64>,
}

/// Rules 611.2 / 603.7 / 114.2: the spell or ability that created a
/// continuous effect, a delayed triggered ability or an emblem, as it was
/// when it did, for display (its source may have left since, 400.7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct EffectOrigin {
    /// The spell, or the ability's source, as it was then.
    pub source: ObjectId,
    /// Its name.
    pub name: String,
    /// Its card, for an image and hover; `None` for a token without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oracle_id: Option<crate::card::OracleId>,
    /// The oracle text of the ability that created it (`StackEntry::text`);
    /// `None` for a spell (its card's text is the whole card) or an ability
    /// without text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Rules 603.7 / 603.12 / 106.6: what created a delayed or reflexive
/// triggered ability, and when that one triggers: its words are its
/// creator's about it (`queries::printed`). For display.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct CreatedBy {
    pub origin: EffectOrigin,
    pub when: TriggersWhen,
}

/// When a triggered ability that a spell or ability created triggers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum TriggersWhen {
    /// Rule 603.7: at a later moment.
    Delayed(DelayedAt),
    /// Rule 603.12: "when you do", as it's created.
    Reflexive,
    /// Rule 106.6: as the mana its creator made is spent.
    ManaSpent,
}

/// A triggered ability that has triggered but has not been put on the stack
/// yet (rule 603.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PendingTrigger {
    /// Rule 603.2d: the "it triggers an additional time" abilities that
    /// applied to it, each as the permanent it's on and its place among that
    /// permanent's abilities: one that applies to several events of a "one
    /// or more" ability's group does so once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub doubled_by: Vec<(ObjectId, u32)>,
    /// For a delayed or reflexive trigger: what the ability that created it
    /// had triggered on, for the words its own event says nothing about.
    #[serde(default, skip_serializing_if = "Roles::is_empty")]
    pub outer_roles: Roles,
    pub controller: PlayerId,
    /// Rules 603.3d / 601.2c: the player who chooses its targets, when the
    /// ability says another player does ("its controller chooses target
    /// creature ..."); `None`: its controller.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_chooser: Option<PlayerId>,
    /// `ObjectId::NONE` for an ability with no source (rule 702.179d).
    pub source: ObjectId,
    /// Rules 400.7 / 603.7c: for one a resolving ability created, the object
    /// that ability's "this" was then, which its own "this" means as long
    /// as it stays that object; `None`: its source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_found: Option<ObjectId>,
    pub source_name: String,
    pub targets: Vec<TargetSpec>,
    pub effect: Effect,
    /// The object or player the trigger event was about, made available to
    /// the effect as the target index after the chosen targets.
    pub triggering: Option<Target>,
    /// A player the event was about ("that player"), after `triggering`.
    pub triggering_player: Option<PlayerId>,
    /// The other object or player the event was about
    /// (`GameEvent::related`: what became the target, the damage's source,
    /// the activated ability), after `triggering_player`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triggering_related: Option<Target>,
    /// Rules 603.10a / 115.7: when `triggering` is a spell or ability on
    /// the stack, the objects it targeted as this ability triggered
    /// (`StackEntry::triggering_targets`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triggering_targets: Option<crate::stack::RecordedTargets>,
    /// A number carried by the event (damage dealt, life gained).
    pub event_amount: i32,
    /// The excess damage in the event (`Amount::EventExcessDamage`).
    #[serde(default, skip_serializing_if = "crate::event::is_zero_i32")]
    pub event_excess: i32,
    /// The mana the triggering event spent (rules 603.2, 702.24a: "whenever
    /// its cumulative upkeep is paid, ... for each {B} or {R} spent this
    /// way"; `Amount::EventManaSpent`), or produced (106.12a: "whenever
    /// [a land] is tapped for mana"; `SourceRelation::ColorOfEventMana`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub event_mana: Vec<crate::mana::ManaType>,
    /// Rule 701.38: the votes the triggering event was about
    /// (`GameEvent::PlayersFinishedVoting`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub votes: Vec<crate::mechanics::vote::Vote>,
    /// The counters the triggering events put on what it's about, by kind
    /// (rules 122.6, 603.2c: "the same number and kind of counters",
    /// `Effect::PutThoseCounters`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub event_counters: Vec<(crate::object::CounterKind, u32)>,
    /// Targets fixed before the ability triggered (delayed triggers).
    pub preset_targets: Vec<Target>,
    /// Which ability of the source this is (for "once each turn" bookkeeping).
    pub ability_index: Option<usize>,
    /// Which one, whatever other abilities the source gains or loses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ability_identity: Option<crate::object::AbilityIdentity>,
    /// The ability's oracle text, carried onto the stack for display.
    #[serde(default)]
    pub text: Option<String>,
    /// For a delayed or reflexive one, which has no text of its own: what
    /// created it, carried onto the stack for display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<Box<CreatedBy>>,
    /// Modes of a modal triggered ability; the chosen one replaces `effect`
    /// and `targets` as it is put on the stack.
    pub modes: Vec<crate::ability::SpellMode>,
    /// "Choose one that hasn't been chosen" (rule 700.2c).
    pub modes_once: bool,
    /// Rule 700.2d: how many modes are chosen ("Choose two —"); 0 or 1
    /// means one.
    #[serde(default)]
    pub modes_choose: u32,
    /// Rule 700.2b: "choose up to ...": fewer modes, none included, may be
    /// chosen.
    #[serde(default)]
    pub modes_up_to: bool,
    /// Rule 700.2d: "choose one or more" / "one or both": with
    /// `modes_up_to`, at least this many modes before stopping.
    #[serde(default)]
    pub modes_min: u32,
    /// "Choose one that hasn't been chosen this turn" (rule 700.2).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modes_once_each_turn: bool,
    /// "Choose one at random" (rules 700.2, 700.2b): the mode is chosen
    /// at random as it's put on the stack.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub modes_at_random: bool,
    /// Rule 700.2d: "choose [up to] X", X computed as it's put on the stack
    /// (603.3c); `modes_choose` once it's known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modes_choose_amount: Option<crate::effect::Amount>,
    /// Rule 700.2d: the modes chosen so far, in order, while more are to
    /// be chosen.
    #[serde(default)]
    pub modes_chosen: Vec<usize>,
    /// The group of triggers its controller puts on the stack at the same
    /// time (rule 603.3b), carried onto `StackEntry::trigger_batch`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch: Option<u32>,
    /// The value of X the ability uses (a reflexive trigger keeps the X paid
    /// by the ability that created it).
    #[serde(default)]
    pub x: u32,
    /// Rule 603.2c: for a "whenever one or more ..." ability
    /// (`Trigger::OneOrMore`, `Trigger::OneOrMoreOnEach`), the group of
    /// simultaneous events it triggered on (`History::group`), so it
    /// doesn't trigger again for the others (about the same object or
    /// player, for `OneOrMoreOnEach`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<u32>,
    /// Rule 603.2c: for a "whenever one or more [objects] ..." ability, the
    /// objects its pattern matched among those simultaneous events: its
    /// `Objects::LastMoved` as it resolves ("them", "one of them"), their
    /// number its `Amount::EventAmount` ("that many").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub group_objects: Vec<ObjectId>,
    /// The id its stack entry gets (`StackEntry::ability_id`), fixed as it
    /// triggers so an ability that triggers on its triggering (rule 603.2,
    /// `GameEvent::AbilityTriggered`) can refer to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ability_id: Option<ObjectId>,
    /// Rule 701.27g: for a delayed trigger, how many times its source had
    /// transformed when it was created (otherwise that's counted as the
    /// ability goes on the stack).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_transformations: Option<u32>,
    /// Rule 702.165a: it's a backup ability, carried onto
    /// `StackEntry::backup`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub backup: bool,
    /// Rule 201.5a: the object whose effect granted the ability, for text
    /// naming it (`TriggeredAbility::granted_by`); carried onto the stack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granted_by: Option<ObjectId>,
}

impl PendingTrigger {
    /// What its event was about, by name.
    pub(crate) fn roles(&self) -> Roles {
        Roles {
            object: self.triggering,
            player: self.triggering_player,
            other: self.triggering_related,
        }
        .or(self.outer_roles)
    }
}

/// Rule 103.5: bookkeeping for the current mulligan round.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct MulliganState {
    /// (player, chose to mulligan) for players who decided this round.
    pub decided: Vec<(PlayerId, bool)>,
    /// Rule 103.6: players who have taken their opening-hand actions.
    pub opening_actions_done: Vec<PlayerId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct PlayerConfig {
    pub name: String,
    /// The deck; index 0 is the top of the library before shuffling.
    pub deck: Vec<CardDefinition>,
    /// Rules 100.4 / 400.11a: the player's sideboard, their cards outside
    /// the game (`Player::sideboard`), which a wish or learn may bring in.
    #[serde(default)]
    pub sideboard: Vec<CardDefinition>,
    /// Rules 103.2b / 702.139a: the card of the sideboard (its index) the
    /// player reveals as their companion; the game refuses to start if it
    /// has no companion ability or the deck doesn't meet its condition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub companion: Option<usize>,
}

impl PlayerConfig {
    /// A player with this deck and no sideboard.
    pub fn new(name: impl Into<String>, deck: Vec<CardDefinition>) -> Self {
        PlayerConfig {
            name: name.into(),
            deck,
            sideboard: vec![],
            companion: None,
        }
    }

    /// With this sideboard (rule 100.4).
    pub fn with_sideboard(mut self, sideboard: Vec<CardDefinition>) -> Self {
        self.sideboard = sideboard;
        self
    }

    /// Revealing the sideboard card at `index` as their companion (rules
    /// 103.2b, 702.139a).
    pub fn with_companion(mut self, index: usize) -> Self {
        self.companion = Some(index);
        self
    }
}

fn sixty() -> u32 {
    60
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GameConfig {
    pub players: Vec<PlayerConfig>,
    pub seed: u64,
    /// Set to `false` in tests to keep decks in the given order.
    pub shuffle: bool,
    /// `None` picks at random (rule 103.1).
    pub starting_player: Option<PlayerId>,
    /// Set to `false` to skip the mulligan decisions (everyone keeps).
    pub mulligans: bool,
    pub starting_life: i32,
    /// Rule 100.2a: the format's minimum deck size (60 constructed, 40
    /// limited), for "at least N cards more than the minimum deck size".
    #[serde(default = "sixty")]
    pub minimum_deck_size: u32,
}

impl GameConfig {
    /// Rule 100.1a: a two-player game.
    pub fn two_player(deck_a: Vec<CardDefinition>, deck_b: Vec<CardDefinition>) -> Self {
        GameConfig {
            players: vec![
                PlayerConfig::new("Player 1", deck_a),
                PlayerConfig::new("Player 2", deck_b),
            ],
            seed: 0,
            shuffle: true,
            starting_player: None,
            mulligans: true,
            starting_life: 20,
            minimum_deck_size: 60,
        }
    }

    /// `player`'s sideboard (rule 100.4): their cards outside the game.
    pub fn with_sideboard(mut self, player: PlayerId, sideboard: Vec<CardDefinition>) -> Self {
        if let Some(p) = self.players.get_mut(player.0 as usize) {
            p.sideboard = sideboard;
        }
        self
    }

    /// `player` reveals the card of their sideboard at `index` as their
    /// companion (rules 103.2b, 702.139a).
    pub fn with_companion(mut self, player: PlayerId, index: usize) -> Self {
        if let Some(p) = self.players.get_mut(player.0 as usize) {
            p.companion = Some(index);
        }
        self
    }

    /// The format's minimum deck size (rule 100.2a).
    pub fn with_minimum_deck_size(mut self, n: u32) -> Self {
        self.minimum_deck_size = n;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SetupError {
    #[error("a game needs at least two players")]
    NotEnoughPlayers,
    #[error("player {0} has an empty deck")]
    EmptyDeck(usize),
    #[error("starting player {0} does not exist")]
    NoSuchStartingPlayer(PlayerId),
    /// Rule 702.139a: the card revealed as player N's companion isn't in
    /// their sideboard or has no companion ability.
    #[error("player {0}'s companion is not a sideboard card with companion")]
    NotACompanion(usize),
    /// Rules 103.2b / 702.139a: player N's starting deck doesn't meet their
    /// companion's condition.
    #[error("player {0}'s starting deck doesn't meet their companion's condition")]
    CompanionConditionNotMet(usize),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
// The derived (de)serialization is `GameState::serialize` /
// `GameState::deserialize`; loading completes the card table after it
// (see the `Deserialize` impl below).
#[serde(remote = "Self")]
pub struct GameState {
    pub status: GameStatus,
    /// Rule 103.4: the starting life total (for "greater than your starting
    /// life total").
    pub starting_life: i32,
    /// Indexed by `PlayerId`.
    #[serde(deserialize_with = "crate::player::load_players")]
    pub players: Vec<Player>,
    pub objects: crate::shared::Shared<BTreeMap<ObjectId, crate::shared::Shared<GameObject>>>,
    pub battlefield: Vec<ObjectId>,
    pub exile: Vec<ObjectId>,
    /// Bottom of the stack first; the last entry resolves next.
    pub stack: Vec<StackEntry>,
    /// Rule 732.1: the game's day/night designation; `None` (neither) as
    /// the game starts (`mechanics::day_night`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_night: Option<crate::mechanics::day_night::DayNight>,
    /// Rules 726.1 / 726.3: the monarch; `None` until an effect has a player
    /// become it (`mechanics::monarch`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monarch: Option<PlayerId>,
    /// Rules 727.1 / 727.3: the player who has the initiative; `None` until
    /// an effect has a player take it (`mechanics::initiative`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub initiative: Option<PlayerId>,
    pub turn: TurnState,
    /// The player who currently has priority (rule 117). `None` while a
    /// decision is pending or the game hasn't started.
    pub priority: Option<PlayerId>,
    /// Rule 117.4: how many players have passed in succession.
    pub consecutive_passes: usize,
    pub pending: Option<Decision>,
    /// Rule 608.2d: the spell or ability whose resolution is waiting on
    /// `pending` (an `EffectChoice`).
    pub paused_resolution: Option<PausedResolution>,
    pub pending_triggers: Vec<PendingTrigger>,
    /// Triggered abilities waiting for the end of their group of
    /// simultaneous events to know whether they trigger (`HeldTrigger`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub held_triggers: Vec<HeldTrigger>,
    pub continuous_effects: crate::shared::Shared<Vec<ContinuousEffect>>,
    /// Delayed triggered abilities waiting for their moment (rule 603.7).
    pub delayed_triggers: Vec<DelayedTrigger>,
    /// Rule 116.2c: actions effects let a player take later ("until end of
    /// turn, you may pay {1} any time you could cast an instant"), until
    /// end of turn.
    #[serde(default)]
    pub special_actions: Vec<SpecialActionGrant>,
    /// Permissions to play cards from exile or graveyards ("you may play
    /// that card this turn").
    pub play_permissions: Vec<PlayPermission>,
    /// The objects in the command zone (rule 408): emblems (114) and the
    /// others whose abilities function there, and cards put there (a
    /// commander, `GameState::card_in_command_zone`), whose abilities do only
    /// if they say so (113.6b).
    pub command: Vec<ObjectId>,
    /// Permanents whose "as this enters" choice hasn't been made yet
    /// (rule 614.12a); their entry completes once it is.
    pub entering: Vec<EnteringChoice>,
    /// Rule 611.2e: characteristic changes that apply to these objects as
    /// they enter the battlefield (keyed by their id before they move).
    #[serde(default)]
    pub entering_with: Vec<(ObjectId, crate::effect::CharacteristicChanges)>,
    /// Last known information (rules 113.7a, 608.2h): objects that left the
    /// battlefield this turn, keyed by the id they got in their new zone
    /// (and their old one), spells that left the stack this turn, keyed
    /// by their id on the stack, and cards that left a graveyard, exile, the
    /// command zone or a hand this turn, keyed by their id there.
    pub last_known: crate::departed::Departed,
    /// Rules 608.2h / 707.10: the stack entries (targets, modes, X and
    /// other choices) of spells that left the stack this turn other than
    /// by resolving, and of abilities countered this turn (or resolved while
    /// something on the stack targeted them), by their id
    /// there, so "copy that spell" / "copy that ability" still copies one
    /// countered in response; a resolving instant's or sorcery's entry until
    /// it has resolved, and after that as long as its epic ability copies it
    /// (702.50a). A mana ability with {X} in its activation cost too, which
    /// never was on the stack (605.3b) but may be copied onto it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_stack: Vec<crate::stack::StackEntry>,
    /// Rules 608.2g / 608.2n: the ability that's resolving, which stays on
    /// the stack until it has, so a spell cast while its instructions are
    /// followed can target it. Kept apart from `stack`, where whatever is
    /// put there meanwhile goes above it, as nothing else changes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolving_ability: Option<Box<crate::stack::StackEntry>>,
    /// Rules 608.2h / 400.7: cards that left a graveyard, exile, the
    /// command zone or a hand this turn after leaving the battlefield earlier this
    /// turn, keyed by their id in that zone: how they last existed there.
    /// (`last_known` keeps, under the same id, how the permanent they were
    /// last existed, which that permanent's "this" abilities look back at,
    /// 603.10a.)
    #[serde(default, skip_serializing_if = "crate::departed::Departed::is_empty")]
    pub last_known_off_battlefield: crate::departed::Departed,
    /// Rule 700.1: the events of this turn and the previous one, which
    /// "this turn" / "last turn" texts look back at (rule 603.10).
    #[serde(default)]
    pub history: crate::event::History,
    /// Rules 610.3 / 610.3d: cards to return from "until [this] leaves"
    /// exile (or phased-out permanents that phase in, 610.4), gathered while the event that ended the durations finishes,
    /// then returned together (see `zones::return_until_exiled`).
    #[serde(default)]
    pub until_returns: Vec<ObjectId>,
    /// Rule 610.3: cards in exile until an event happens
    /// (`Effect::ExileUntilEvent`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exiled_until: Vec<ExiledUntil>,
    /// Rule 611.2f: effects waiting for the next matching spell a player
    /// casts this turn: (player, spell filter, ability it gains).
    #[serde(default)]
    pub next_spell_effects: Vec<(PlayerId, crate::target::ObjectFilter, Ability)>,
    /// While `Some`, permanents entering the battlefield hold back their
    /// "enters" triggers, so that several entering at once see each other
    /// (rule 603.6a: they entered simultaneously).
    #[serde(default)]
    pub simultaneous_entries: Option<Vec<ObjectId>>,
    /// While `Some`, the instruction being followed puts permanents onto
    /// the battlefield attacking (rule 508.4): each creature entering
    /// enters attacking, as part of that event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entering_attacking: Option<EnteringAttacking>,
    /// Rule 701.23a: the player searching their library now, as the
    /// instruction being followed has them do: from when they look at it to
    /// when they've found what they want
    /// (`StaticAbility::ControlledWhileSearching` asks).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub searching: Option<PlayerId>,
    pub mulligan: MulliganState,
    pub next_object_id: u32,
    pub next_timestamp: u64,
    pub rng: Rng,
    /// Rule 616.1e: the orders of replacement effects the engine chose for
    /// players during the `apply` call that returned this state, where the
    /// order mattered (see `ReplacementChoice` for the client contract).
    /// Emptied by every `apply` call.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub replacement_choices: Vec<ReplacementChoice>,
    /// The `GameAction::WithReplacementOrder` overrides of the `apply` call
    /// in progress; always empty outside one.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub replacement_order: Vec<crate::action::ReplacementOrder>,
    /// The controller of the spell or ability whose instructions are being
    /// followed (rule 608.2), for what caused an event (rule 603.2: "a
    /// spell or ability an opponent controls causes ..."); `None` outside
    /// a resolution, so always outside an `apply` call.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub resolving: Option<Resolving>,
    /// Rules 601.2c / 601.2f: the card being cast and the targets chosen
    /// for it, while they're checked and while its total cost is determined
    /// ("spells you cast that target a creature cost {2} less"); the object
    /// has the X announced (202.3e). `None` otherwise, so always outside an
    /// `apply` call or a client's question about casting it.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub casting_targets: Option<(ObjectId, Vec<Target>)>,
    /// Rules 601.2a / 601.2g-h: the card being cast, while its costs are
    /// paid: it's on the stack by then, so it's in no zone's list and nothing
    /// moves it (`zones::begin_to_pay_for`). Its object keeps the zone it's
    /// cast from until they're paid. `None` otherwise, so always outside an
    /// `apply` call.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub paid_for: Option<PaidFor>,
    /// Rule 601.3: the permission a card is being played by, when its player
    /// named it (`CastSpell::permission`); `None` otherwise, so always
    /// outside an `apply` call or a client's question about playing it.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub playing_by: Option<PlayingBy>,
    /// Rule 702.167a: the player activating a craft ability, while they
    /// pay its costs (602.2), for what moves then
    /// (`GameEvent::ZoneChange::crafting`); `None` otherwise, so always
    /// outside an `apply` call.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub crafting: Option<PlayerId>,
    /// Rule 701.21a: the permanent being sacrificed, while it moves
    /// (`GameEvent::ZoneChange::sacrificed`); `None` otherwise.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub sacrificing: Option<ObjectId>,
    /// Rule 701.25a: the card being put into the graveyard by surveilling,
    /// while it moves (`GameEvent::ZoneChange::surveilled`); `None`
    /// otherwise.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub surveilling: Option<ObjectId>,
    /// Rule 615.7: how the shielded player divided a prevention shield
    /// among the sources of damage being dealt at the same time
    /// (`Decision::PreventionShieldChoice`), kept from the answer until that
    /// damage is dealt; empty otherwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shield_divisions: Vec<ShieldDivision>,
    /// The action that asks the pending decision, if it happens again with
    /// the answer (`engine::ask`); `None` for a decision the game goes on
    /// from, or with none pending.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub under_way: Option<Box<ActionUnderWay>>,
    /// The spell or ability whose instructions ask the pending decision, if
    /// the action under way happens again with the answer (`paused_resolution`
    /// has the one waiting there otherwise): for display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_by: Option<Box<Resolving>>,
    /// Only while an `apply` call runs.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub asking: Asking,
    /// Rules 401.4 / 404.3: the cards replacement effects put on top or at
    /// the bottom of a library, and those put into a graveyard when its
    /// order matters, in the current group of simultaneous events, for
    /// their owner to order once it ends (`zones::order_arrivals`).
    /// Always empty outside an `apply` call.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub arrivals: Vec<Arrival>,
    /// Rules 615.10 / 615.7 / 616.1: what the controllers of static
    /// prevention abilities chose about the damage being dealt at the same
    /// time (`Decision::OptionalPreventionChoice`,
    /// `Decision::PreventionDivisionChoice`), kept from the answer until
    /// that damage is dealt; empty otherwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub static_preventions: Vec<StaticPreventionChoice>,
    /// Rule 615.10: how much of each source's damage each static
    /// prevention ability preventing N of a source's damage together
    /// (`PreventionAmount::NPerSource`) has prevented of the damage being
    /// dealt at the same time. Always empty outside the dealing of damage,
    /// so outside an `apply` call.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub static_prevented: Vec<StaticPrevented>,
    /// Rules 615.5 / 510.2: the static prevention effects with an
    /// additional effect ("if damage would be dealt to [it], prevent that
    /// damage and [effect]") that applied to the damage being dealt at the
    /// same time, with what each applied to; their additional effects
    /// follow once that damage is dealt (`damage::dealt_at_once`). Always
    /// empty outside the dealing of damage, so outside an `apply` call.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub prevented_at_once: Vec<PreventedAtOnce>,
    /// Rule 603.10a: how the permanents on the battlefield were just
    /// before the first of the current group of simultaneous events
    /// (603.2c) took one of them off the battlefield: leaves-the-battlefield
    /// abilities, and the last known information of each permanent that
    /// leaves in that group, look back to it. Taken as that first one
    /// leaves; a convenience of the running engine, never saved.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub before_departures: BeforeDepartures,
    /// What the `apply` call that returned this state did, oldest first
    /// (its automatic passes included): one message per entry
    /// (`queries::log_text` has them in words). Emptied by every `apply` call, so a client keeps the game's history itself,
    /// appending each call's entries to what it already shows; a state
    /// built without `apply` (a new game, a `Scenario`) holds what setting
    /// it up did. The rules never read it (the history they read is
    /// `history`). A state saved when the log held the whole game loads
    /// with it, and the next `apply` returns only its own entries; one
    /// saved when entries were plain text reads each as text shown as it
    /// is.
    pub log: crate::shared::Shared<Vec<crate::i18n::Message>>,
    /// The card table (`crate::card_table`): every card and token
    /// definition the game may need, by oracle id — the game's cards and
    /// what they can bring in (tokens, a named card, a meld pair's back
    /// face, the dungeons). The rules read definitions only from here
    /// during play; one they need that isn't here refuses the action
    /// (`InvalidAction::MissingCards`). Saved like the game's cards
    /// (`saved_cards`): each printed card or token by reference to its
    /// oracle id, in either form, since clients read cards from the
    /// objects. A state saved without it, or with cards it lacks, gets it
    /// completed as it loads, from the engine's cards.
    #[serde(default, with = "crate::saved_cards::table")]
    #[schemars(with = "std::collections::BTreeMap<String, crate::saved_cards::SavedCard>")]
    pub card_table: crate::card_table::CardTable,
    /// The definitions the rules needed during the current `apply` call
    /// that the card table doesn't have; that call then refuses
    /// (`InvalidAction::MissingCards`). Always empty between calls.
    #[serde(skip)]
    #[schemars(skip)]
    #[doc(hidden)]
    pub missing_cards: Vec<crate::card::OracleId>,
}

impl Serialize for GameState {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        GameState::serialize(self, s)
    }
}

impl<'de> Deserialize<'de> for GameState {
    /// The state as saved, its card table completed from the engine's
    /// cards (`crate::card_table`): a state saved before games carried
    /// their cards gets its table here, from its cards and what they
    /// reference.
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut state = GameState::deserialize(d)?;
        crate::engine::control::update_older_save(&mut state);
        state.complete_card_table(&crate::card_table::Registry);
        Ok(state)
    }
}

/// Rule 603.10a: the battlefield just before the current group of
/// simultaneous events began taking permanents off it
/// (`GameState::before_departures`): each permanent's characteristics,
/// for the group it was taken in (the turn and `History::group`). It is
/// derived from the state, so states compare equal whatever it holds.
#[doc(hidden)]
#[derive(Clone, Debug, Default)]
pub struct BeforeDepartures {
    pub(crate) group: Option<(u32, u32)>,
    pub(crate) characteristics:
        std::sync::Arc<BTreeMap<ObjectId, std::sync::Arc<crate::card::CardDefinition>>>,
    /// Rule 701.15b: the players who had goaded each, for those goaded.
    pub(crate) goaded: BTreeMap<ObjectId, Vec<PlayerId>>,
    /// Rule 506.5: the only one attacking and the only one blocking, if
    /// there was one.
    pub(crate) alone_in_combat: Vec<ObjectId>,
    /// Rule 208.4b: the base power of each creature whose power isn't that.
    pub(crate) base_power: BTreeMap<ObjectId, i32>,
    /// Rule 208.4b: likewise its base toughness.
    pub(crate) base_toughness: BTreeMap<ObjectId, i32>,
    /// Which abilities the triggered ones with a limit ("only once each
    /// turn") and those that look back were, by their index among those
    /// characteristics.
    pub(crate) identities: Vec<(ObjectId, usize, crate::object::AbilityIdentity)>,
}

impl PartialEq for BeforeDepartures {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for BeforeDepartures {}

/// Rule 615.7: which damage a prevention or redirection shield applies to,
/// as the shielded player chose, of the damage being dealt at the same time
/// by two or more sources or to two or more recipients it protects.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ShieldDivision {
    /// The shield: the timestamp of its continuous effect.
    pub shield: u64,
    /// The shielded player or permanent the damage is dealt to.
    pub recipient: Target,
    /// How much of each source's damage the shield prevents (or
    /// redirects); empty when only `share` was chosen.
    pub prevented: Vec<(ObjectId, u32)>,
    /// Rule 615.7: of a shield protecting several recipients, how much of
    /// the damage to this one it applies to, as the player divided it among
    /// them (`Decision::ShieldRecipientChoice`), before (or without) a
    /// division among its sources: in the order the damage is dealt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share: Option<u32>,
}

/// Rules 615.10 / 615.7 / 616.1: a choice the controller of a static
/// prevention ability made about one source's damage to one player or
/// permanent being dealt at the same time (`GameState::static_preventions`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct StaticPreventionChoice {
    /// The permanent whose static ability it is.
    pub prevention: ObjectId,
    /// The ability's number among that permanent's abilities.
    pub ability: usize,
    /// The source of the damage.
    pub source: ObjectId,
    /// The player or permanent the damage would be dealt to.
    pub recipient: Target,
    /// "You may prevent ..." (`PreventionAmount::Optional`): whether the
    /// player chose to have it apply to this damage.
    pub applies: bool,
    /// Rule 615.7: of "prevent N of that damage" counting all of a
    /// source's damage (`PreventionAmount::NPerSource`), how much of N the
    /// player had it prevent of the damage to this recipient; `None` when
    /// they didn't divide it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share: Option<u32>,
}

/// Rule 615.10: what a static prevention ability preventing N of a
/// source's damage together prevented of that source's damage to one
/// recipient (`GameState::static_prevented`).
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaticPrevented {
    /// The ability: its permanent and number.
    pub ability: (ObjectId, usize),
    /// The source of the damage.
    pub source: ObjectId,
    /// What the damage was to.
    pub recipient: Target,
    /// The damage prevented.
    pub amount: u32,
}

/// Rules 615.5 / 510.2: a static prevention effect with an additional
/// effect that applied to damage being dealt at the same time
/// (`GameState::prevented_at_once`).
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreventedAtOnce {
    /// The effect: its source and the index of the static ability.
    pub effect: (ObjectId, usize),
    /// What it protects: the object or player the damage was to.
    pub to: crate::target::Target,
    /// Its controller, who follows the additional effect.
    pub controller: PlayerId,
    /// The additional effect.
    pub then: crate::effect::Effect,
    /// The damage it applied to, in all.
    pub amount: i32,
    /// Of that, the damage it prevented (rule 615.12: none of
    /// unpreventable damage).
    pub prevented: i32,
}

/// The static abilities of an object that apply now
/// (`GameState::active_statics`), read where its characteristics hold them:
/// `iter` copies none, `into_iter` each one asked for.
#[derive(Clone, Default)]
pub(crate) struct ActiveStatics {
    card: Option<Arc<CardDefinition>>,
    /// Which of its abilities they are.
    which: Vec<usize>,
}

impl ActiveStatics {
    pub(crate) fn iter(&self) -> impl Iterator<Item = &StaticAbility> {
        let abilities = self.card.iter().map(|card| &card.abilities);
        abilities.flat_map(|all| self.which.iter().filter_map(|i| Self::unwrapped(&all[*i])))
    }

    pub(crate) fn contains(&self, st: &StaticAbility) -> bool {
        self.iter().any(|x| x == st)
    }

    /// What `a` says without the "as long as" that holds (rule 611.3a), and
    /// the cost to ignore it that no one paid (116.2d).
    fn unwrapped(a: &Ability) -> Option<&StaticAbility> {
        let Ability::Static(st) = a else {
            return None;
        };
        let mut st: &StaticAbility = st;
        if let StaticAbility::Conditional { ability, .. } = st {
            st = ability;
        }
        if let StaticAbility::MayIgnore { ability, .. } = st {
            st = ability;
        }
        Some(st)
    }
}

impl IntoIterator for ActiveStatics {
    type Item = StaticAbility;
    type IntoIter = Box<dyn Iterator<Item = StaticAbility>>;

    fn into_iter(self) -> Self::IntoIter {
        let ActiveStatics { card, which } = self;
        let Some(card) = card.filter(|_| !which.is_empty()) else {
            return Box::new(std::iter::empty());
        };
        let ability = move |i| Self::unwrapped(&card.abilities[i]).cloned();
        Box::new(which.into_iter().filter_map(ability))
    }
}

impl GameState {
    /// The controller of the spell or ability resolving now, if any (rule
    /// 603.2: what caused an event).
    pub(crate) fn resolving_controller(&self) -> Option<PlayerId> {
        self.resolving.as_ref().map(|r| r.controller)
    }

    /// Rule 115.1: the targets chosen for the spell `id` (`spells_only`) or
    /// a spell or ability whose source is `id`: on the stack, or resolving
    /// now (608.1: it has left the stack while it resolves).
    pub(crate) fn chosen_targets_of(&self, id: ObjectId, spells_only: bool) -> Option<&[Target]> {
        let on_stack = self
            .stack
            .iter()
            .find(|e| e.source_object() == id && (!spells_only || e.is_spell()));
        match on_stack {
            Some(e) => Some(&e.targets),
            None => self
                .resolving
                .as_ref()
                .filter(|r| r.source == id && (!spells_only || r.spell))
                .map(|r| r.targets.as_slice())
                // Rules 601.2c / 601.2f: a card being cast, its targets
                // chosen, as its total cost is determined.
                .or_else(|| {
                    self.casting_targets
                        .as_ref()
                        .filter(|(card, _)| *card == id)
                        .map(|(_, targets)| {
                            crate::engine::casting::note_targets_asked();
                            targets.as_slice()
                        })
                }),
        }
    }

    /// A new game ([`GameState::new_with_cards`]), its card table
    /// completed from the card registry.
    pub fn new(config: GameConfig) -> Result<GameState, SetupError> {
        GameState::new_with_cards(config, &crate::card_table::Registry)
    }

    /// A new game from `config`: the decks become libraries (shuffled
    /// unless `shuffle` is off), the sideboards stay outside the game, and
    /// the game's card table holds the players' cards and what they can
    /// bring in, from `source` (`GameState::complete_card_table`).
    pub fn new_with_cards(
        config: GameConfig,
        source: &dyn crate::card_table::DefinitionSource,
    ) -> Result<GameState, SetupError> {
        if config.players.len() < 2 {
            return Err(SetupError::NotEnoughPlayers);
        }
        for (i, p) in config.players.iter().enumerate() {
            if p.deck.is_empty() {
                return Err(SetupError::EmptyDeck(i));
            }
        }
        let n = config.players.len();
        let names: Vec<&str> = config.players.iter().map(|p| p.name.as_str()).collect();
        let mut state = GameState::blank(&names, config.starting_life, config.seed);
        for (i, p) in config.players.iter().enumerate() {
            let pid = PlayerId(i as u8);
            let mut library: Vec<ObjectId> = p
                .deck
                .iter()
                .map(|card| state.new_object(card.clone(), pid, Zone::Library(pid)))
                .collect();
            if config.shuffle {
                state.rng.shuffle(&mut library);
            }
            // Rule 103.2a: the deck it starts with, before the companion.
            state.players[i].starting_deck_size = library.len() as u32;
            state.players[i].library = library;
            // Rules 100.4 / 400.11a: the sideboard is outside the game.
            state.players[i].sideboard = p.sideboard.clone();
            // Rules 103.2b / 702.139a-b: a companion revealed from it, if
            // the starting deck meets its condition.
            if let Some(index) = p.companion {
                let condition = p
                    .sideboard
                    .get(index)
                    .and_then(crate::mechanics::companion::condition)
                    .ok_or(SetupError::NotACompanion(i))?;
                let deck = state.players[i].library.clone();
                if !crate::mechanics::companion::deck_meets(
                    &state,
                    pid,
                    &deck,
                    condition,
                    config.minimum_deck_size,
                ) {
                    return Err(SetupError::CompanionConditionNotMet(i));
                }
                state.players[i].companion = p.sideboard[index].oracle_id.clone();
            }
        }
        let starting = match config.starting_player {
            Some(p) => {
                if p.0 as usize >= n {
                    return Err(SetupError::NoSuchStartingPlayer(p));
                }
                p
            }
            None => PlayerId(state.rng.below(n as u64) as u8),
        };
        state.turn.active_player = starting;
        state.complete_card_table(source);
        state.log(msg!("log-first-turn", player = state.player_arg(starting)));
        crate::engine::mulligan::begin(&mut state, config.mulligans);
        Ok(state)
    }

    /// A game with players but no cards, not started. Used by `new` and by
    /// [`crate::scenario::Scenario`].
    pub(crate) fn blank(names: &[&str], starting_life: i32, seed: u64) -> GameState {
        GameState {
            status: GameStatus::Mulligans,
            starting_life,
            players: names
                .iter()
                .enumerate()
                .map(|(i, name)| Player::new(PlayerId(i as u8), name, starting_life))
                .collect(),
            objects: BTreeMap::new().into(),
            battlefield: vec![],
            exile: vec![],
            stack: vec![],
            day_night: None,
            monarch: None,
            initiative: None,
            turn: TurnState {
                number: 0,
                active_player: PlayerId(0),
                step: Step::Untap,
                blockers_pending: vec![],
                attackers_chosen: None,
                repeat_cleanup: false,
                extra_combat_phases: 0,
                extra_combat_attackers: vec![],
                extra_combat_ids: vec![],
                combat_phase_id: None,
                attackers_this_combat: None,
                extra_turns: vec![],
                extra_turns_after_next: vec![],
                extra_turn: None,
                after_extra_turns: None,
                declare_attackers_began: false,
                upkeep_ended: false,
                after_skip: vec![],
                had_attackers: false,
                blockers_declared: false,
                extra_steps: vec![],
                phases_after: vec![],
                phases_after_main_phase: vec![],
                lone_step_phase: false,
                end_turn_requested: false,
                end_combat_requested: false,
                damage_assignment_pending: vec![],
                damage_assigned: vec![],
                first_strikers: vec![],
            },
            priority: None,
            consecutive_passes: 0,
            pending: None,
            paused_resolution: None,
            pending_triggers: vec![],
            held_triggers: vec![],
            continuous_effects: Default::default(),
            delayed_triggers: vec![],
            special_actions: vec![],
            play_permissions: vec![],
            command: vec![],
            entering: vec![],
            entering_with: vec![],
            last_known: Default::default(),
            left_stack: vec![],
            resolving_ability: None,
            last_known_off_battlefield: Default::default(),
            history: crate::event::History::default(),
            until_returns: vec![],
            exiled_until: vec![],
            next_spell_effects: vec![],
            simultaneous_entries: None,
            entering_attacking: None,
            searching: None,
            mulligan: MulliganState::default(),
            next_object_id: 1,
            next_timestamp: 1,
            rng: Rng::new(seed),
            replacement_choices: vec![],
            replacement_order: vec![],
            resolving: None,
            casting_targets: None,
            paid_for: None,
            playing_by: None,
            crafting: None,
            sacrificing: None,
            surveilling: None,
            shield_divisions: vec![],
            under_way: None,
            asked_by: None,
            asking: Asking::default(),
            arrivals: vec![],
            static_preventions: vec![],
            static_prevented: vec![],
            prevented_at_once: vec![],
            before_departures: BeforeDepartures::default(),
            log: Default::default(),
            card_table: Default::default(),
            missing_cards: vec![],
        }
    }

    // ----- lookups -------------------------------------------------------

    pub fn player(&self, id: PlayerId) -> &Player {
        &self.players[id.0 as usize]
    }

    pub fn player_mut(&mut self, id: PlayerId) -> &mut Player {
        &mut self.players[id.0 as usize]
    }

    pub fn has_player(&self, id: PlayerId) -> bool {
        (id.0 as usize) < self.players.len()
    }

    pub fn object(&self, id: ObjectId) -> Option<&GameObject> {
        self.objects.get(&id).map(|o| &**o)
    }

    pub fn object_mut(&mut self, id: ObjectId) -> Option<&mut GameObject> {
        self.objects.get_mut(&id).map(|o| &mut **o)
    }

    pub fn players_in_game(&self) -> impl Iterator<Item = PlayerId> + '_ {
        self.players.iter().filter(|p| p.in_game()).map(|p| p.id)
    }

    /// The player whose turn came before `player`'s in turn order.
    pub fn player_before(&self, player: PlayerId) -> PlayerId {
        let mut p = player;
        loop {
            let next = self.next_player_in_game(p);
            if next == player {
                return p;
            }
            p = next;
        }
    }

    pub fn opponents(&self, of: PlayerId) -> Vec<PlayerId> {
        self.players_in_game().filter(|p| *p != of).collect()
    }

    /// The next player in turn order who is still in the game (rule 102.1).
    pub fn next_player_in_game(&self, after: PlayerId) -> PlayerId {
        let n = self.players.len();
        let mut i = after.0 as usize;
        for _ in 0..n {
            i = (i + 1) % n;
            if self.players[i].in_game() {
                return PlayerId(i as u8);
            }
        }
        after
    }

    /// Players in APNAP order (rule 101.4).
    pub fn apnap_order(&self) -> Vec<PlayerId> {
        let n = self.players.len();
        let start = self.turn.active_player.0 as usize;
        (0..n)
            .map(|k| PlayerId(((start + k) % n) as u8))
            .filter(|p| self.player(*p).in_game())
            .collect()
    }

    pub fn is_finished(&self) -> bool {
        matches!(self.status, GameStatus::Finished { .. })
    }

    /// The player the engine is waiting on: the one who must answer the
    /// pending decision, or the one who has priority.
    pub fn expected_actor(&self) -> Option<PlayerId> {
        self.pending
            .as_ref()
            .map(Decision::player)
            .or(self.priority)
    }

    pub fn permanents(&self) -> impl Iterator<Item = &GameObject> + '_ {
        self.battlefield.iter().filter_map(|id| self.object(*id))
    }

    pub fn permanents_controlled_by(&self, player: PlayerId) -> Vec<ObjectId> {
        self.permanents()
            .filter(|o| o.controller == player)
            .map(|o| o.id)
            .collect()
    }

    pub fn creatures_controlled_by(&self, player: PlayerId) -> Vec<ObjectId> {
        let _layers = self.layer_session();
        self.permanents()
            .filter(|o| {
                o.controller == player
                    && self
                        .characteristics_arc(o.id)
                        .is_some_and(|c| c.is_creature())
            })
            .map(|o| o.id)
            .collect()
    }

    /// Finds a card in a player's hand by oracle id.
    pub fn find_in_hand(&self, player: PlayerId, card: &OracleId) -> Option<ObjectId> {
        self.player(player)
            .hand
            .iter()
            .copied()
            .find(|id| self.objects[id].card.oracle_id.as_ref() == Some(card))
    }

    /// Finds a permanent controlled by `player` by oracle id.
    pub fn find_on_battlefield(&self, player: PlayerId, card: &OracleId) -> Option<ObjectId> {
        self.permanents()
            .find(|o| o.controller == player && o.card.oracle_id.as_ref() == Some(card))
            .map(|o| o.id)
    }

    /// All permanents controlled by `player` with the given oracle id.
    pub fn find_all_on_battlefield(&self, player: PlayerId, card: &OracleId) -> Vec<ObjectId> {
        self.permanents()
            .filter(|o| o.controller == player && o.card.oracle_id.as_ref() == Some(card))
            .map(|o| o.id)
            .collect()
    }

    /// Finds a card in a player's graveyard by oracle id.
    pub fn find_in_graveyard(&self, player: PlayerId, card: &OracleId) -> Option<ObjectId> {
        self.player(player)
            .graveyard
            .iter()
            .copied()
            .find(|id| self.objects[id].card.oracle_id.as_ref() == Some(card))
    }

    /// Name-based variant of `find_in_hand` (for humans and tests).
    pub fn find_in_hand_named(&self, player: PlayerId, name: &str) -> Option<ObjectId> {
        self.player(player)
            .hand
            .iter()
            .copied()
            .find(|id| self.objects[id].card.name == name)
    }

    /// Name-based variant of `find_on_battlefield`; also finds tokens.
    pub fn find_on_battlefield_named(&self, player: PlayerId, name: &str) -> Option<ObjectId> {
        self.permanents()
            .find(|o| o.controller == player && o.card.name == name)
            .map(|o| o.id)
    }

    /// Name-based variant of `find_in_graveyard`.
    pub fn find_in_graveyard_named(&self, player: PlayerId, name: &str) -> Option<ObjectId> {
        self.player(player)
            .graveyard
            .iter()
            .copied()
            .find(|id| self.objects[id].card.name == name)
    }

    // ----- current characteristics (rule 613) --------------------------

    /// Rules 202.3 / 202.3e: the mana value of an object that exists now,
    /// the X chosen for a spell on the stack counted.
    pub(crate) fn mana_value(&self, id: ObjectId) -> Option<u32> {
        let card = self.characteristics_arc(id)?;
        Some(self.object(id)?.mana_value_as(&card))
    }

    /// Current power of a creature (rule 208.3: a noncreature has none;
    /// 208.3a: effects on a noncreature's power and toughness exist all the
    /// same and show once it's a creature, as does a Vehicle's printed
    /// power and toughness, 301.7a-b):
    /// its characteristics after layer 7 (rules 613.1g, 613.4).
    /// Rules 208.5 / 208.2b: a creature with no value for its power (a "*"
    /// set only as it enters, while it's elsewhere) has power 0.
    /// Rule 208.3: a noncreature object that isn't on the battlefield has
    /// the power and toughness printed on it, if any (a Vehicle spell or
    /// card).
    pub fn power(&self, id: ObjectId) -> Option<i32> {
        let c = self.characteristics_arc(id)?;
        if c.is_creature() {
            return Some(c.power.unwrap_or(0));
        }
        c.power
            .filter(|_| self.object(id).is_none_or(|o| o.zone != Zone::Battlefield))
    }

    /// Current toughness of a creature (0 if it has no value, rule 208.5),
    /// or of a noncreature that isn't on the battlefield (208.3).
    pub fn toughness(&self, id: ObjectId) -> Option<i32> {
        let c = self.characteristics_arc(id)?;
        if c.is_creature() {
            return Some(c.toughness.unwrap_or(0));
        }
        c.toughness
            .filter(|_| self.object(id).is_none_or(|o| o.zone != Zone::Battlefield))
    }

    /// Rules 208.4 / 208.4b: a creature's base power: its power after
    /// characteristic-defining abilities and effects that set it (layers
    /// 7a-b), ignoring counters and effects that only modify it.
    pub fn base_power(&self, id: ObjectId) -> Option<i32> {
        if !self.characteristics_arc(id)?.is_creature() {
            return None;
        }
        Some(crate::layers::base_power(self, id).unwrap_or(0))
    }

    /// Rules 208.4 / 208.4b: a creature's base toughness, as `base_power`.
    pub fn base_toughness(&self, id: ObjectId) -> Option<i32> {
        if !self.characteristics_arc(id)?.is_creature() {
            return None;
        }
        Some(crate::layers::base_toughness(self, id).unwrap_or(0))
    }

    /// Rules 121.2b / 121.3: whether `player` can draw a card now ("each
    /// player can't draw more than one card each turn").
    pub fn can_draw(&self, player: PlayerId) -> bool {
        self.can_draw_cards(player, 1)
    }

    /// Rules 121.2b / 121.3: whether `player` can draw that many cards now,
    /// one after the other: may choose to, or pay a cost that includes it.
    pub(crate) fn can_draw_cards(&self, player: PlayerId, count: u32) -> bool {
        let Some(before_the_last) = count.checked_sub(1) else {
            return true;
        };
        let drawn = self.cards_drawn_this_turn(player) + before_the_last;
        !self.player_cant(player, |event| match event {
            ProposedEvent::Draw {
                who, already_drawn, ..
            } if drawn >= *already_drawn => Some(*who),
            _ => None,
        })
    }

    /// Rule 101.2: whether a spell or ability `cause` controls can't cause
    /// `player` to do `what` ("spells and abilities your opponents control
    /// can't cause you to ...", "triggered abilities you control can't cause
    /// you to ... creature tokens you control"), to `object` if it's one it
    /// would happen to (`StaticAbility::CantCauseYouTo`).
    pub(crate) fn cant_cause(
        &self,
        player: PlayerId,
        cause: PlayerId,
        what: CausedAction,
        object: Option<ObjectId>,
    ) -> bool {
        let triggered = self
            .resolving
            .as_ref()
            .is_some_and(|r| r.triggered && r.controller == cause);
        let _layers = self.layer_session();
        self.player_has(player, |st| {
            let StaticAbility::CantCauseYouTo {
                causes,
                discard,
                sacrifice,
                exile,
                objects,
            } = st
            else {
                return false;
            };
            let forbids = match what {
                CausedAction::Discard => *discard,
                CausedAction::Sacrifice => *sacrifice,
                CausedAction::Exile => *exile,
            };
            let caused = match causes {
                Causes::OpponentsSpellsAndAbilities => cause != player,
                Causes::YourTriggeredAbilities => cause == player && triggered,
            };
            forbids
                && caused
                && objects.as_ref().is_none_or(|f| {
                    object.is_some_and(|id| {
                        crate::engine::targets::object_matches(
                            self,
                            f,
                            id,
                            Asker::new(player, None),
                        )
                    })
                })
        })
    }

    /// `cant_cause` for the spell or ability resolving now, if one is: a
    /// cost paid meanwhile for something else isn't caused by it.
    fn resolving_cant_cause(&self, what: CausedAction, object: ObjectId) -> bool {
        let (Some(cause), Some(player)) = (
            self.resolving_controller(),
            self.object(object).map(|o| o.controller),
        ) else {
            return false;
        };
        self.cant_cause(player, cause, what, Some(object))
    }

    /// Rules 701.13a / 101.2: whether the spell or ability resolving now
    /// can't cause the permanent's controller to exile it.
    pub(crate) fn cant_be_exiled_by_this(&self, id: ObjectId) -> bool {
        self.object(id).is_some_and(|o| o.is_on_battlefield())
            && self.resolving_cant_cause(CausedAction::Exile, id)
    }

    /// Rules 101.2 / 614.17: whether something says that an event `is_it`
    /// recognizes can't happen (`StaticAbility::Cant`); it's given each
    /// forbidden event with the object whose ability forbids it.
    pub(crate) fn cant_happen(
        &self,
        mut is_it: impl FnMut(&ProposedEvent, &GameObject) -> bool,
    ) -> bool {
        let _layers = self.layer_session();
        self.static_sources().any(|src| {
            self.active_statics(src).iter().any(
                |st| matches!(st, StaticAbility::Cant(events) if events.iter().any(|e| is_it(e, src))),
            )
        })
    }

    /// `cant_happen` for an event that happens to `player`: `whose` says
    /// whom each forbidden event is about, if it's one of those meant. A
    /// player who paid to ignore an effect isn't affected by it (116.2d).
    pub(crate) fn player_cant(
        &self,
        player: PlayerId,
        whose: impl Fn(&ProposedEvent) -> Option<crate::ability::Who>,
    ) -> bool {
        self.cant_happen(|event, src| {
            whose(event).is_some_and(|who| {
                Self::who_ok(who.for_source(self, src.id), player, src.controller)
                    && !self.ignores_effect_of(player, src.id)
            })
        })
    }

    /// Rules 701.23 / 101.2: whether `searcher`, following an effect
    /// `controller` controls, can't search `owner`'s library.
    pub(crate) fn cant_search(
        &self,
        searcher: PlayerId,
        owner: PlayerId,
        controller: PlayerId,
    ) -> bool {
        let own = searcher == controller && owner == searcher;
        self.player_cant(searcher, |event| match event {
            ProposedEvent::SearchLibrary { who, own_effect } if own || !own_effect => Some(*who),
            _ => None,
        })
    }

    /// Rule 116.2d: whether `player` paid to ignore the effect of
    /// `source`'s static ability this turn (`StaticAbility::IgnoresEffectOf`).
    pub(crate) fn ignores_effect_of(&self, player: PlayerId, source: ObjectId) -> bool {
        self.command_sources().any(|o| {
            o.controller == player
                && o.card.abilities.iter().any(|a| {
                    matches!(a, Ability::Static(StaticAbility::IgnoresEffectOf { source: s }) if *s == source)
                })
        })
    }

    /// Rule 116.2d: the special actions static abilities offer now ("any
    /// player may pay {2} for that player to ignore this effect until end
    /// of turn"), one for each player who doesn't ignore it yet; they
    /// follow `special_actions` in `GameAction::TakeSpecialAction`'s
    /// numbering (`all_special_actions`).
    pub(crate) fn static_special_actions(&self) -> Vec<SpecialActionGrant> {
        let _layers = self.layer_session();
        let mut out = vec![];
        for src in self.static_sources() {
            // One offer to each player for all of a source's `MayIgnore`
            // abilities.
            for (player, costs) in self.ignorable(src) {
                let (cost, costs) = match &costs[..] {
                    [crate::ability::Cost::Mana(cost)] => (cost.clone(), vec![]),
                    _ => (crate::mana::ManaCost::default(), costs),
                };
                out.push(SpecialActionGrant {
                    controller: player,
                    source: src.id,
                    source_name: src.card.name.clone(),
                    cost,
                    costs,
                    effect: crate::effect::Effect::player_gets(
                        crate::effect::PlayerRef::Controller,
                        StaticAbility::IgnoresEffectOf { source: src.id },
                    ),
                    targets: vec![],
                    stops: None,
                    ends: None,
                });
            }
        }
        // Rule 116.2e: "you may discard this card any time you could cast an
        // instant", from its owner's hand.
        for id in self.players.iter().flat_map(|p| p.hand.iter()) {
            let discards = self
                .ability_list(*id)
                .iter()
                .any(|a| matches!(a, Ability::Static(StaticAbility::MayDiscardThis)));
            if discards && let Some(card) = self.object(*id) {
                out.push(SpecialActionGrant {
                    controller: card.owner,
                    source: *id,
                    source_name: card.card.name.clone(),
                    cost: crate::mana::ManaCost::default(),
                    costs: vec![crate::ability::Cost::DiscardThis],
                    effect: crate::effect::Effect::seq(vec![]),
                    targets: vec![],
                    stops: None,
                    ends: None,
                });
            }
        }
        out
    }

    /// Rule 116.2: every special action a player may be offered: those
    /// effects allowed (`special_actions`, 116.2c) then those static
    /// abilities offer (116.2d, 116.2e), numbered in that order for
    /// `GameAction::TakeSpecialAction`.
    pub fn all_special_actions(&self) -> Vec<SpecialActionGrant> {
        let mut all = self.special_actions.clone();
        all.extend(self.static_special_actions());
        all
    }

    /// An exception to rule 704.5i: whether a static ability keeps the
    /// planeswalker `id` from being put into its owner's graveyard for
    /// having 0 loyalty.
    pub(crate) fn zero_loyalty_exempt(&self, id: ObjectId) -> bool {
        let _layers = self.layer_session();
        self.static_sources().any(|src| {
            self.active_statics(src).iter().any(|st| {
                matches!(st, StaticAbility::NotPutIntoGraveyardForZeroLoyalty { filter }
                    if targets::object_matches(self, filter, id, Asker::new(src.controller, Some(src.id))))
            })
        })
    }

    /// Rule 113.6i: whether counters of `kind` can't be put on `id` ("this
    /// creature can't have counters put on it", 122.6: "can't have +1/+1
    /// counters put on them"), including by its own ability while it is
    /// entering the battlefield.
    pub(crate) fn cant_have_counters(
        &self,
        id: ObjectId,
        kind: &crate::object::CounterKind,
    ) -> bool {
        self.cant_happen(|event, src| {
            matches!(event, ProposedEvent::CountersPut { on, counter, .. }
                if counter.as_ref().is_none_or(|c| c == kind)
                    && targets::object_matches(self, on, id, Asker::new(src.controller, Some(src.id))))
        })
    }

    /// Rules 122.1 / 101.2: whether counters of `kind` can't be removed from
    /// `id`.
    pub(crate) fn cant_lose_counters(
        &self,
        id: ObjectId,
        kind: &crate::object::CounterKind,
    ) -> bool {
        self.cant_happen(|event, src| {
            matches!(event, ProposedEvent::CountersRemoved { from, counter }
                if counter.as_ref().is_none_or(|c| c == kind)
                    && targets::object_matches(self, from, id, Asker::new(src.controller, Some(src.id))))
        })
    }

    /// The kinds of counters on `id` that can be removed, with how many of
    /// each.
    pub(crate) fn removable_counters(
        &self,
        id: ObjectId,
    ) -> Vec<(crate::object::CounterKind, u32)> {
        self.object(id)
            .into_iter()
            .flat_map(|o| &o.counters)
            .filter(|(kind, n)| **n > 0 && !self.cant_lose_counters(id, kind))
            .map(|(kind, n)| (kind.clone(), *n))
            .collect()
    }

    /// Rules 118.3 / 701.26b: whether a cost can't be paid by untapping `id`:
    /// it can't become untapped, or it has a stun counter that can't be
    /// removed instead (122.1d; when it can, that pays the cost, 118.11).
    pub(crate) fn cant_untap_for_cost(&self, id: ObjectId) -> bool {
        let stun = crate::object::CounterKind::stun();
        self.cant_become_untapped(id)
            || (self.object(id).is_some_and(|o| o.counter(&stun) > 0)
                && self.cant_lose_counters(id, &stun))
    }

    /// The abilities the card `id` would have as `player` casts it: its
    /// current ones and those "[spells] you cast have ..." statics give it
    /// (rule 610.5), e.g. a granted casualty.
    pub fn abilities_as_cast(&self, id: ObjectId, player: PlayerId) -> AbilitiesAsCast {
        let Some(def) = self.characteristics_arc(id) else {
            return AbilitiesAsCast::Own(AbilityList::default());
        };
        crate::engine::casting::abilities_as_cast(self, &def, id, player)
    }

    /// All abilities an object currently has: printed (113.3), granted by
    /// resolved effects and by static abilities (layer 6, 613.1f), minus
    /// those removed.
    pub fn abilities_of(&self, id: ObjectId) -> Vec<Ability> {
        self.ability_list(id).to_vec()
    }

    /// [`abilities_of`](Self::abilities_of), shared instead of copied: the
    /// current characteristics, read as the list of abilities.
    pub fn ability_list(&self, id: ObjectId) -> AbilityList {
        AbilityList(self.characteristics_arc(id))
    }

    /// Rule 113.7a: what the abilities of `source` have done is noted on it
    /// or, once that permanent has left the battlefield this turn, on its
    /// last known information (`resolve::source_to_note_on`).
    pub(crate) fn noted_on(&self, source: ObjectId) -> Option<&GameObject> {
        let object = self.object(source);
        if !object.is_some_and(|o| o.is_on_battlefield())
            && let Some(was) = self.last_known.get(&source)
        {
            return Some(was);
        }
        object
    }

    /// Which ability the one numbered `index` now among the object's is,
    /// whatever else it gains or loses ([`crate::object::AbilityIdentity`]).
    pub(crate) fn ability_identity(
        &self,
        id: ObjectId,
        index: usize,
    ) -> crate::object::AbilityIdentity {
        crate::layers::identity(self, id, index)
            .unwrap_or(crate::object::AbilityIdentity::Index(index))
    }

    /// Rule 613: the object's current characteristics: its copiable values
    /// with every continuous effect applied through the layer system
    /// (`crate::layers`). Rule 613.5: nothing is stored; the layers are
    /// applied afresh whenever characteristics are asked for, so changes
    /// are instantaneous. Power and toughness are the final values.
    pub fn characteristics(&self, id: ObjectId) -> Option<CardDefinition> {
        self.characteristics_arc(id).map(Arc::unwrap_or_clone)
    }

    /// `characteristics`, shared rather than copied: what code that only
    /// reads them should use (it's much cheaper).
    pub fn characteristics_arc(&self, id: ObjectId) -> Option<Arc<CardDefinition>> {
        crate::layers::characteristics(self, id)
    }

    /// Runs `f` with the layer system's results memoized for this state
    /// (for code asking about many objects at once).
    pub fn with_layers<R>(&self, f: impl FnOnce() -> R) -> R {
        crate::layers::with_session(self, f)
    }

    /// How many times this thread has worked out an object's
    /// characteristics through the layers (rule 613), memoized results
    /// aside: for tests that bound the layer system's work.
    #[doc(hidden)]
    pub fn layer_computations() -> u64 {
        crate::layers::computations()
    }

    /// Keeps the layer system's results memoized for this state while the
    /// returned guard lives: `let _layers = s.layer_session();` at the top
    /// of a function that only reads `s` and asks about many objects.
    pub(crate) fn layer_session(&self) -> crate::layers::SessionScope<'_> {
        crate::layers::session(self)
    }

    /// Evaluates an amount that doesn't depend on targets, for `player`
    /// ("you") and `source` ("this"). `Amount::X` is the X the source was
    /// cast with (rule 107.3, "enters with X counters").
    pub fn evaluate_amount(
        &self,
        amount: &Amount,
        player: PlayerId,
        source: Option<ObjectId>,
    ) -> i32 {
        self.evaluate_amount_affecting(amount, player, source, None)
    }

    /// `evaluate_amount` for a static ability's effect on the object
    /// `affected` ("its", `Objects::Affected`: rules 611.3a, 613.4c).
    pub(crate) fn evaluate_amount_affecting(
        &self,
        amount: &Amount,
        player: PlayerId,
        source: Option<ObjectId>,
        affected: Option<ObjectId>,
    ) -> i32 {
        let mut ctx = ResolutionContext::new(player, source.unwrap_or(ObjectId(u32::MAX)));
        ctx.x = source
            .and_then(|id| self.object(id))
            .map(|o| o.x)
            .unwrap_or(0);
        ctx.affected = affected;
        crate::engine::resolve::amount(self, &ctx, amount)
    }

    /// `amount` for an effect of the object `id`'s own static ability on
    /// it, which reads the object as it is: a card in a graveyard has no
    /// memory of the choices made for the permanent it was (rules 400.7,
    /// 604.3).
    pub(crate) fn evaluate_own_amount(&self, amount: &Amount, id: ObjectId) -> i32 {
        let Some(o) = self.object(id) else { return 0 };
        let mut ctx = ResolutionContext::new(o.controller, id);
        ctx.x = o.x;
        ctx.affected = Some(id);
        ctx.source_as_it_is = true;
        crate::engine::resolve::amount(self, &ctx, amount)
    }

    /// Rule 608.2i (looking back in time): how many spells `player` cast this turn match the filter, judged by
    /// the cards as they were cast.
    pub fn spells_cast_this_turn(
        &self,
        filter: &crate::target::ObjectFilter,
        player: PlayerId,
        source: Option<ObjectId>,
    ) -> i32 {
        crate::engine::history::count(
            self,
            &crate::event::EventFilter::new(crate::event::EventKind::SpellCast)
                .object(filter.clone()),
            crate::event::Window::ThisTurn,
            crate::engine::asker::Asker::new(player, source),
        )
    }

    /// Rule 305.2: how many lands `player` has played this turn.
    pub fn lands_played_this_turn(&self, player: PlayerId) -> u32 {
        self.history.this_turn.count(
            crate::event::EventKind::LandPlayed,
            |e| matches!(e, crate::event::GameEvent::LandPlayed { player: p, .. } if *p == player),
        ) as u32
    }

    /// Rule 121.1: how many cards `player` has drawn this turn.
    pub fn cards_drawn_this_turn(&self, player: PlayerId) -> u32 {
        self.history.this_turn.count(
            crate::event::EventKind::Drew,
            |e| matches!(e, crate::event::GameEvent::Drew { player: p, .. } if *p == player),
        ) as u32
    }

    /// Rule 106.7: every type of mana the permanent `id` could produce now:
    /// what its mana abilities would add if they resolved, ignoring whether
    /// their costs could be paid. An ability that itself depends on what
    /// other permanents could produce counts each permanent once, so two
    /// such abilities looking at each other produce nothing (106.5). A
    /// permanent that has left the battlefield is judged as it last existed
    /// there (608.2h).
    pub fn could_produce(&self, id: ObjectId) -> Vec<ManaType> {
        let _layers = self.layer_session();
        let mut out = vec![];
        self.could_produce_into(id, &mut vec![], &mut out);
        out.sort();
        out.dedup();
        out
    }

    fn could_produce_into(&self, id: ObjectId, seen: &mut Vec<ObjectId>, out: &mut Vec<ManaType>) {
        if seen.contains(&id) {
            return;
        }
        seen.push(id);
        // Rule 608.2h: one that has left the battlefield, as it last existed
        // there ("the sacrificed land").
        let Some(obj) = self.last_known_object(id) else {
            return;
        };
        let there = self.object(id).is_some_and(|o| o.is_on_battlefield());
        let abilities = if there || !self.last_known.contains_key(&id) {
            self.abilities_of(id)
        } else {
            obj.card.abilities.to_vec()
        };
        for ability in abilities {
            if let Ability::Activated(a) = &ability
                && a.mana_ability
            {
                let tapped = a.costs.contains(&crate::ability::Cost::Tap);
                self.produced_by(&a.effect, obj, tapped, seen, out);
            }
        }
    }

    fn produced_by(
        &self,
        effect: &Effect,
        obj: &GameObject,
        tapped: bool,
        seen: &mut Vec<ObjectId>,
        out: &mut Vec<ManaType>,
    ) {
        use crate::effect::ManaProduce;
        match effect {
            Effect::Sequence(effects) => {
                for e in effects {
                    self.produced_by(e, obj, tapped, seen, out);
                }
            }
            // Rule 106.7: what it would produce as it is now.
            Effect::If {
                condition,
                then,
                otherwise,
            } => {
                let holds = crate::engine::resolve::condition_holds(
                    self,
                    condition,
                    obj.controller,
                    Some(obj.id),
                    false,
                );
                if holds {
                    self.produced_by(then, obj, tapped, seen, out);
                } else if let Some(o) = otherwise {
                    self.produced_by(o, obj, tapped, seen, out);
                }
            }
            // Rule 106.7: whichever way the players answer.
            Effect::AnyPlayerMayPay {
                then, otherwise, ..
            } => {
                for e in then.iter().chain(otherwise) {
                    self.produced_by(e, obj, tapped, seen, out);
                }
            }
            Effect::ProduceMana { mana, .. } => {
                let mut types = vec![];
                self.types_produced(mana, obj, seen, &mut types);
                // Rule 106.7: taking into account the replacement effects
                // that apply (106.12b: as it's tapped for mana), in any
                // possible order.
                let kinds: Vec<Vec<ManaType>> = match mana {
                    ManaProduce::Fixed(kinds) => vec![kinds.clone()],
                    // One mana of each, all at once.
                    ManaProduce::EachColorAmong(_) => vec![types],
                    _ => {
                        // Zero mana has no type.
                        types
                            .into_iter()
                            .map(|t| vec![t; self.amount_produced(mana, t, obj)])
                            .collect()
                    }
                };
                for mana in kinds {
                    for replaced in crate::engine::replacement::possible_replaced_mana(
                        self,
                        obj.id,
                        obj.controller,
                        tapped,
                        mana,
                    ) {
                        out.extend(replaced);
                    }
                }
            }
            _ => {}
        }
    }

    /// How much mana `mana` adds for `obj`'s ability now (rule 608.2h), a
    /// number its cost settles counted as one (`Amount::once_paid_for`), when
    /// `kind` is the type chosen for it ("your devotion to that color");
    /// one for a kind that adds one mana of each type it names.
    pub(crate) fn amount_produced(
        &self,
        mana: &crate::effect::ManaProduce,
        kind: ManaType,
        obj: &GameObject,
    ) -> usize {
        use crate::effect::ManaProduce;
        let n = match mana {
            ManaProduce::Fixed(kinds) => return kinds.len(),
            ManaProduce::Choice { count, .. } => return *count as usize,
            ManaProduce::ChoiceCounted {
                count: Amount::DevotionToChosenColor,
                ..
            } => kind.color().map_or(0, |c| {
                self.evaluate_amount(&Amount::Devotion(vec![c]), obj.controller, Some(obj.id))
            }),
            ManaProduce::ChosenColor { count }
            | ManaProduce::ChoiceCounted { count, .. }
            | ManaProduce::CouldProduce { count, .. }
            | ManaProduce::AnyOfTypesProduced { count }
            | ManaProduce::AnyCombination { count, .. } => {
                self.evaluate_amount(&count.once_paid_for(), obj.controller, Some(obj.id))
            }
            ManaProduce::Per { filter, .. } => {
                targets::matching_objects(self, filter, Asker::new(obj.controller, Some(obj.id)))
                    .len() as i32
            }
            ManaProduce::NotedTypeAndAmount => return obj.noted_amount.len(),
            ManaProduce::DifferentColors { counts, .. } => {
                return counts.iter().sum::<u32>() as usize;
            }
            ManaProduce::NotedType
            | ManaProduce::CircledColors
            | ManaProduce::ChoiceOrChosenColor { .. }
            | ManaProduce::EachColorAmong(_)
            | ManaProduce::OneOfTypesProduced
            | ManaProduce::CommanderColorIdentity
            | ManaProduce::ManaCostOf(_)
            | ManaProduce::ColoredSymbolsOf(_)
            | ManaProduce::Symbols(_) => 1,
        };
        n.max(0) as usize
    }

    /// The types of mana `mana` adds for `obj`'s ability (see `produced_by`),
    /// before any replacement effect.
    pub(crate) fn types_produced(
        &self,
        mana: &crate::effect::ManaProduce,
        obj: &GameObject,
        seen: &mut Vec<ObjectId>,
        out: &mut Vec<ManaType>,
    ) {
        use crate::effect::ManaProduce;
        match mana {
            ManaProduce::Fixed(kinds) => out.extend(kinds.iter().copied()),
            ManaProduce::Choice { options, .. } | ManaProduce::ChoiceCounted { options, .. } => {
                out.extend(options.iter().copied())
            }
            ManaProduce::ChosenColor { .. } => {
                out.extend(obj.chosen_color.map(ManaType::from_color));
            }
            ManaProduce::ChoiceOrChosenColor { options } => {
                out.extend(or_chosen_color(options, obj.chosen_color));
            }
            ManaProduce::CircledColors => out.extend(self.circled_mana(obj.id)),
            ManaProduce::NotedType => out.extend(obj.noted_mana),
            ManaProduce::NotedTypeAndAmount => out.extend(obj.noted_amount.iter().copied()),
            ManaProduce::Per { mana, filter } => {
                if !targets::matching_objects(
                    self,
                    filter,
                    Asker::new(obj.controller, Some(obj.id)),
                )
                .is_empty()
                {
                    out.push(*mana);
                }
            }
            // Rule 106.1a: any of its colors (or named types).
            ManaProduce::AnyCombination {
                options, colors_of, ..
            } => out.extend(self.combination_types(
                options,
                colors_of.as_ref(),
                Asker::new(obj.controller, Some(obj.id)),
            )),
            ManaProduce::EachColorAmong(filter) => {
                for other in targets::matching_objects(
                    self,
                    filter,
                    Asker::new(obj.controller, Some(obj.id)),
                ) {
                    if let Some(c) = self.characteristics_arc(other) {
                        out.extend(c.colors.iter().map(|c| ManaType::from_color(*c)));
                    }
                }
            }
            // Only in triggered mana abilities (106.12a).
            ManaProduce::OneOfTypesProduced | ManaProduce::AnyOfTypesProduced { .. } => {}
            // Rule 903.4f: no commander, no mana.
            ManaProduce::CommanderColorIdentity => {}
            ManaProduce::DifferentColors { options, .. } => out.extend(options.iter().copied()),
            // Only in abilities that aren't mana abilities.
            ManaProduce::ManaCostOf(_)
            | ManaProduce::ColoredSymbolsOf(_)
            | ManaProduce::Symbols(_) => {}
            ManaProduce::CouldProduce {
                of, colors_only, ..
            } => {
                let mut found = vec![];
                // Rules 106.7 / 106.5: about what pays its cost ("the
                // sacrificed land"), it could produce nothing while no cost
                // is paid (`could_produce_by` is told what pays).
                let crate::effect::Objects::Matching(filter) = of else {
                    return;
                };
                for other in targets::matching_objects(
                    self,
                    filter,
                    Asker::new(obj.controller, Some(obj.id)),
                ) {
                    self.could_produce_into(other, seen, &mut found);
                }
                out.extend(
                    found
                        .into_iter()
                        .filter(|m| !colors_only || *m != ManaType::Colorless),
                );
            }
        }
    }

    /// The mana a player may choose among when activating the mana ability
    /// `index` of `source` (`ManaSource::mana_choice`): "Add {B} or {R}",
    /// "one mana of any color", or (rule 106.7) "one mana of any color that
    /// a land an opponent controls could produce"; or the types a
    /// replacement effect offers instead ("if you tap a land for mana, it
    /// produces one mana of a color of your choice instead", 106.12b).
    /// Empty when there is nothing to choose (or, for the last kind, nothing it could add,
    /// rule 106.5).
    pub fn mana_choices(&self, source: ObjectId, index: usize) -> Vec<ManaType> {
        let _layers = self.layer_session();
        match self.ability_list(source).get(index) {
            // What could pay its cost: any of it, until a payment names it.
            Some(Ability::Activated(a)) => {
                let by = self.object(source).map_or(PlayerId(0), |o| o.controller);
                self.mana_choices_of_ability(by, source, a)
            }
            _ => vec![],
        }
    }

    /// `mana_choices` for a mana ability `by` activates (rule 109.5: its
    /// "you"), whatever could pay its cost.
    pub(crate) fn mana_choices_of_ability(
        &self,
        by: PlayerId,
        source: ObjectId,
        ability: &crate::ability::ActivatedAbility,
    ) -> Vec<ManaType> {
        let paid = crate::engine::casting::objects_paying(self, by, source, ability, None);
        self.mana_choices_for(by, source, ability, &paid)
    }

    /// `mana_choices` for the mana ability itself, activated by `by`: what a replacement
    /// effect lets its player choose, if one does, else what it offers with
    /// its cost paid with `paid` (`casting::objects_paying`).
    pub(crate) fn mana_choices_for(
        &self,
        by: PlayerId,
        source: ObjectId,
        ability: &crate::ability::ActivatedAbility,
        paid: &[ObjectId],
    ) -> Vec<ManaType> {
        let replaced = self.replaced_mana_choices(by, source, ability);
        if replaced.is_empty() {
            self.mana_choices_of(by, source, &ability.effect, paid)
        } else {
            replaced
        }
    }

    /// Rules 106.12b / 605.3b: the types to choose among when a
    /// replacement effect has the permanent, tapped for mana, produce "mana
    /// of a color of your choice instead" (`Instead::ProducesType` with
    /// several options): chosen as the ability is activated, in place of
    /// any type or colors the ability itself has its player choose. Empty
    /// when no such effect applies.
    pub(crate) fn replaced_mana_choices(
        &self,
        by: PlayerId,
        source: ObjectId,
        ability: &crate::ability::ActivatedAbility,
    ) -> Vec<ManaType> {
        if !ability.mana_ability || !ability.costs.contains(&crate::ability::Cost::Tap) {
            return vec![];
        }
        let mut out: Vec<ManaType> =
            crate::engine::replacement::mana_replacements(self, source, by, true)
                .into_iter()
                .filter_map(|r| match r.change.instead {
                    crate::ability::Instead::ProducesType { options, .. } if options.len() > 1 => {
                        Some(options)
                    }
                    _ => None,
                })
                .flatten()
                .collect();
        out.sort();
        out.dedup();
        out
    }

    /// Rules 605.3b / 106.12b: the types a mana ability itself has its
    /// player choose among where a replacement effect has them choose too
    /// (`mana_choices` lists that one's), if how much mana it makes depends
    /// on it ("devotion to that color"), the one making the most first;
    /// empty when its own choice makes no difference.
    pub(crate) fn own_mana_choices(
        &self,
        by: PlayerId,
        source: ObjectId,
        ability: &crate::ability::ActivatedAbility,
    ) -> Vec<ManaType> {
        let Some(crate::effect::ManaProduce::ChoiceCounted { options, count }) =
            ability.effect.mana_produced()
        else {
            return vec![];
        };
        if *count != Amount::DevotionToChosenColor
            || self.replaced_mana_choices(by, source, ability).is_empty()
        {
            return vec![];
        }
        let mut options = options.clone();
        options.sort_by_key(|m| {
            let devotion = m.color().map_or(0, |c| {
                self.evaluate_amount(&Amount::Devotion(vec![c]), by, Some(source))
            });
            std::cmp::Reverse(devotion)
        });
        options
    }

    /// Rules 105.1 / 106.1a: the types each mana of "N mana in any
    /// combination of [colors]" may be: `options`, narrowed to the colors
    /// among the objects matching `colors_of` when it's given ("of its
    /// colors"; colorless isn't a color, 105.2c). `colors_of` is already
    /// resolved for a resolving ability.
    pub(crate) fn combination_types(
        &self,
        options: &[ManaType],
        colors_of: Option<&crate::target::ObjectFilter>,
        by: Asker,
    ) -> Vec<ManaType> {
        let Some(filter) = colors_of else {
            return options.to_vec();
        };
        let colors: Vec<ManaType> = targets::matching_objects(self, filter, by)
            .into_iter()
            .filter_map(|o| self.characteristics_arc(o))
            .flat_map(|c| {
                c.colors
                    .iter()
                    .map(|c| ManaType::from_color(*c))
                    .collect::<Vec<_>>()
            })
            .collect();
        options
            .iter()
            .copied()
            .filter(|m| colors.contains(m))
            .collect()
    }

    /// `mana_choices` for the effect of a mana ability `by` controls, `paid`
    /// having paid its cost.
    pub(crate) fn mana_choices_of(
        &self,
        by: PlayerId,
        source: ObjectId,
        effect: &Effect,
        paid: &[ObjectId],
    ) -> Vec<ManaType> {
        use crate::effect::ManaProduce;
        match effect.mana_produced() {
            Some(ManaProduce::Choice { options, .. }) => options.clone(),
            Some(ManaProduce::ChoiceCounted { options, .. }) if options.len() > 1 => {
                options.clone()
            }
            Some(ManaProduce::ChoiceOrChosenColor { options }) => or_chosen_color(
                options,
                self.last_known_object(source).and_then(|o| o.chosen_color),
            ),
            Some(ManaProduce::CircledColors) => self.circled_mana(source),
            Some(mana @ ManaProduce::CouldProduce { .. }) => {
                self.could_produce_by(by, source, mana, paid)
            }
            _ => vec![],
        }
    }

    /// Rule 207.5: the mana of the colors circled on `source`.
    pub(crate) fn circled_mana(&self, source: ObjectId) -> Vec<ManaType> {
        self.characteristics_arc(source)
            .or_else(|| self.last_known_object(source).map(|o| o.card.clone()))
            .map(|c| {
                c.circled_colors
                    .iter()
                    .map(|c| ManaType::from_color(*c))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Rule 106.7: the types of mana `mana` ("any color that [filter] could
    /// produce") offers when `source`'s ability resolves now, `named` being
    /// the objects it is about when it isn't about those matching a filter.
    pub(crate) fn could_produce_by(
        &self,
        by: PlayerId,
        source: ObjectId,
        mana: &crate::effect::ManaProduce,
        named: &[ObjectId],
    ) -> Vec<ManaType> {
        let mut out = vec![];
        if let crate::effect::ManaProduce::CouldProduce {
            of, colors_only, ..
        } = mana
            && !matches!(of, crate::effect::Objects::Matching(_))
        {
            for id in named {
                // (Itself too: a land that untaps or sacrifices itself.)
                self.could_produce_into(*id, &mut vec![], &mut out);
            }
            out.retain(|m| !colors_only || *m != ManaType::Colorless);
            out.sort();
            out.dedup();
            return out;
        }
        let Some(mut obj) = self.object(source).cloned() else {
            return vec![];
        };
        // Rule 109.5: the ability's "you" is the player who activates it,
        // whoever controls the permanent.
        obj.controller = by;
        self.produced_by(
            &Effect::produce(mana.clone()),
            &obj,
            false,
            &mut vec![source],
            &mut out,
        );
        out.sort();
        out.dedup();
        out
    }

    /// Rule 609.4b: whether `player` may spend mana of any type to cast the
    /// card ("you can spend mana of any type to cast creature spells").
    pub fn any_mana_for_spell(&self, player: PlayerId, card: ObjectId) -> bool {
        let _layers = self.layer_session();
        // Rule 400.7h: the effect that let the card be cast also covers the
        // spell it becomes ("mana of any type can be spent to cast that
        // spell").
        self.permissions_to_play(player, card).any(|p| p.any_mana)
            || self.static_sources().any(|src| {
                self.active_statics(src).iter().any(|st| {
                    matches!(st, StaticAbility::AnyManaForSpells { spells }
                    if (src.controller == player || spells.is_for_any_player())
                        && targets::matches_paid_for(self, spells, card, Asker::new(player, Some(src.id))))
                })
            })
    }

    /// Rule 609.4b: whether a static ability lets `player` spend mana as
    /// though it were mana of any color to cast the card.
    pub(crate) fn any_color_for_spell(&self, player: PlayerId, card: ObjectId) -> bool {
        self.static_sources().any(|src| {
            self.active_statics(src).iter().any(|st| {
                matches!(st, StaticAbility::AnyColorForSpells { spells }
                if (src.controller == player || spells.is_for_any_player())
                    && targets::matches_paid_for(self, spells, card, Asker::new(player, Some(src.id))))
            })
        })
    }

    /// For clients: whether an effect lets `player` cast `card` from where
    /// it is without paying its mana cost (rule 118.9): a play permission
    /// or static ability letting it be played for free, or a static
    /// ability or "next spell" effect allowing that wherever it's cast
    /// from (`StaticAbility::CastWithoutPayingManaCost`).
    pub fn may_cast_without_paying_mana_cost(&self, player: PlayerId, card: ObjectId) -> bool {
        let Some(obj) = self.object(card) else {
            return false;
        };
        // Rule 601.3: a free permission for some spells only ("you may cast
        // Equipment spells this way without paying their mana costs"):
        // the card as it would be cast.
        self.permissions_to_play(player, card).any(|p| {
            p.has_begun(self)
                && p.free
                && p.spells.as_ref().is_none_or(|spells| {
                    crate::engine::targets::matches_as_cast(
                        self,
                        spells,
                        &obj.copiable_values(),
                        player,
                        card,
                        obj.zone,
                        Asker::new(player, p.source),
                    )
                })
        }) || self
            .static_play_permissions(player, card)
            .iter()
            .any(|p| p.free)
            || crate::engine::casting::may_cast_without_paying(
                self, player, card, &obj.card, obj.zone,
            )
    }

    /// Rule 118.9: the alternative costs static abilities of permanents
    /// allow `player` for `card` if they cast it now, from the zone
    /// it's in ("you may pay {W}{U}{B}{R}{G} rather than pay the mana cost
    /// for spells you cast"), each with the permanent allowing it, then
    /// those effects allow for their next spell (611.2f, "rather than pay
    /// the mana cost of the next spell you cast this turn, you may ...":
    /// no permanent's), in the order `Payment::alternative_instance` counts
    /// them; one allowed "once each turn" that allowed a spell this turn
    /// isn't listed.
    pub fn spell_alternative_costs(&self, player: PlayerId, card: ObjectId) -> Vec<AllowedCost> {
        let _layers = self.layer_session();
        let next = self
            .next_spell_effects
            .iter()
            .filter(|(p, spells, _)| {
                *p == player
                    && self.object(card).is_some_and(|obj| {
                        targets::matches_as_cast(
                            self,
                            spells,
                            &obj.copiable_values(),
                            player,
                            card,
                            obj.zone,
                            Asker::new(player, None),
                        )
                    })
            })
            .filter_map(|(_, _, ability)| match ability {
                Ability::Static(st) => Some((None, player, st.clone())),
                _ => None,
            });
        let used_this_turn = |src: ObjectId| {
            let casts = crate::event::EventKind::SpellCast;
            self.history.this_turn.any(casts, |e| {
                matches!(e, crate::event::GameEvent::SpellCast { allowed_by: Some(by), .. } if *by == src)
            })
        };
        self.static_sources()
            .flat_map(|src| {
                self.active_statics(src)
                    .into_iter()
                    .map(move |st| (Some(src.id), src.controller, st))
            })
            .chain(next)
            .filter_map(|(src, controller, st)| match st {
                StaticAbility::SpellAlternativeCost {
                    spells,
                    cost,
                    once_each_turn,
                    casters,
                    x_is,
                    other,
                    as_though_flash,
                } if GameState::who_ok(casters, player, controller)
                    && !(once_each_turn && src.is_some_and(used_this_turn))
                    && targets::object_matches(self, &spells, card, Asker::new(player, src)) =>
                {
                    // Rule 107.3c: the X the ability defines, of that spell.
                    let cost = match &x_is {
                        Some(amount) => {
                            let x = self.evaluate_amount(amount, player, Some(card)).max(0);
                            crate::engine::tap_to_pay::with_x(&cost, x as u32)
                        }
                        None => cost,
                    };
                    // Rule 601.2f: "life equal to that spell's mana value",
                    // locked in (its X being 0, 107.3b).
                    let other = other
                        .into_iter()
                        .map(|cost| match cost {
                            Cost::PayLifeAmount(n) => Cost::PayLife(
                                self.evaluate_amount(&n, player, Some(card)).max(0) as u32,
                            ),
                            cost => cost,
                        })
                        .collect();
                    Some(AllowedCost {
                        by: src,
                        mana: cost,
                        other,
                        as_though_flash,
                    })
                }
                _ => None,
            })
            .collect()
    }

    /// Rule 601.3: the permission `card` is being played by, when its player
    /// named it.
    pub(crate) fn named_permission(&self, card: ObjectId) -> Option<ObjectId> {
        self.playing_by
            .filter(|by| by.card == card)
            .map(|by| by.source)
    }

    /// The effects letting `player` play `card`, whether or not each does
    /// now: only the named one's, when they named one (`named_permission`).
    pub(crate) fn permissions_to_play(
        &self,
        player: PlayerId,
        card: ObjectId,
    ) -> impl Iterator<Item = &PlayPermission> {
        let named = self.named_permission(card);
        let theirs = move |p: &&PlayPermission| p.player == player && p.card == card;
        // Rule 608.2g: offered by the resolving effect, it's cast on its terms.
        let offered = self
            .play_permissions
            .iter()
            .filter(theirs)
            .any(|p| p.while_resolving);
        self.play_permissions
            .iter()
            .filter(theirs)
            .filter(move |p| {
                if offered {
                    p.while_resolving
                } else {
                    named.is_none() || p.source == named
                }
            })
    }

    /// Rule 608.2g: `cards` are no longer offered by the resolving effect.
    pub(crate) fn end_offer(&mut self, cards: &[ObjectId]) {
        self.play_permissions
            .retain(|p| !(p.while_resolving && cards.contains(&p.card)));
    }

    /// Rules 601.3 / 305.1: a static ability of a permanent `player`
    /// controls lets them play `card` from the zone it's in now ("you may
    /// cast creature spells from the top of your library", "you may cast
    /// spells from your hand without paying their mana costs"): the first
    /// such ability (`static_play_permissions` lists them all).
    pub fn static_play_permission(&self, player: PlayerId, card: ObjectId) -> Option<StaticPlay> {
        self.static_play_permissions_as_proposed(player, card, None)
            .into_iter()
            .next()
    }

    /// Rules 601.3 / 305.1: every static ability letting `player` play
    /// `card` from the zone it's in now. Several may (One with the
    /// Multiverse's "you may cast spells from the top of your library" and
    /// its once-each-turn free cast); the player plays it by whichever
    /// they choose (118.9: the free one only when they cast it without
    /// paying its mana cost).
    pub fn static_play_permissions(&self, player: PlayerId, card: ObjectId) -> Vec<StaticPlay> {
        self.static_play_permissions_as_proposed(player, card, None)
    }

    /// Rules 601.3 / 305.1: whether `zone` is `player`'s graveyard, or
    /// another player's whose cards they may play as though they were in
    /// theirs (`StaticAbility::PlayFromOtherGraveyardsAsYours`).
    pub(crate) fn in_graveyard_to_play_from(&self, player: PlayerId, zone: Zone) -> bool {
        match zone {
            Zone::Graveyard(p) => {
                p == player
                    || self.player_has(player, |st| {
                        matches!(st, StaticAbility::PlayFromOtherGraveyardsAsYours)
                    })
            }
            _ => false,
        }
    }

    /// `static_play_permissions`, for a spell proposed with `x` chosen
    /// (rule 601.3b): a permission for spells with a mana value judges it
    /// with that X (202.3e).
    pub(crate) fn static_play_permissions_as_proposed(
        &self,
        player: PlayerId,
        card: ObjectId,
        x: Option<u32>,
    ) -> Vec<StaticPlay> {
        let _layers = self.layer_session();
        // Rule 609.4: a card in another player's graveyard, played as though
        // it were in this one's: whose graveyard doesn't matter.
        let as_in_yours = self.object(card).is_some_and(|o| {
            matches!(o.zone, Zone::Graveyard(p) if p != player)
                && self.in_graveyard_to_play_from(player, o.zone)
        });
        let permits = |filter: &crate::target::ObjectFilter, src: ObjectId| {
            let anyones;
            let filter = if as_in_yours {
                let you = crate::target::ControllerFilter::You;
                anyones = filter
                    .clone()
                    .without(&crate::target::Predicate::Owner(you))
                    .without(&crate::target::Predicate::Controller(you));
                &anyones
            } else {
                filter
            };
            let by = Asker::new(player, Some(src));
            let by = x.map_or(by, |x| by.proposing(card, x));
            targets::object_matches(self, filter, card, by)
        };
        let card_types: Vec<crate::card::CardType> = self
            .object(card)
            .map(|o| o.card.types.clone())
            .unwrap_or_default();
        if !self.could_have_static(|st| matches!(st, StaticAbility::MayPlay { .. })) {
            return vec![];
        }
        let named = self.named_permission(card);
        self.static_sources()
            .filter(|src| named.is_none_or(|n| n == src.id))
            .flat_map(|src| {
                // Rule 113.1b: a permission a resolved effect gave the player
                // ("you may play a card you own from outside the game this
                // turn"), with the effect that gave it (its timestamp).
                let given_by = self.effect_giving(src).map(|e| e.timestamp);
                let statics = self.active_statics(src);
                // Rules 601.2f / 118.7a: "spells you cast this way cost {N}
                // less to cast".
                let less: u32 = statics
                    .iter()
                    .map(|st| match st {
                        StaticAbility::PlayedThisWayCostsLess(n) => *n,
                        _ => 0,
                    })
                    .sum();
                statics
                    .into_iter()
                    .map(move |st| (src.id, src.controller, st, given_by, less))
            })
            .filter_map(|(src, controller, st, given_by, less)| match st {
                StaticAbility::MayPlay {
                    filter,
                    cast_only,
                    free,
                    once_per_type,
                    condition,
                    additional_costs,
                    life_for_mana_value,
                    exiled_instead_of_graveyard,
                } if (controller == player || filter.is_for_any_player())
                    && permits(&filter, src)
                    && condition
                        .as_ref()
                        // Rule 601.3: a permission an effect gave once ends
                        // as it's used (`StaticPlay::given_by`), so its
                        // "once" holds while it lasts.
                        .and_then(|c| match given_by {
                            Some(_) => c.without_permission_unused(),
                            None => Some(c.clone()),
                        })
                        .is_none_or(|c| {
                            crate::engine::resolve::condition_holds(
                                self,
                                &c,
                                player,
                                Some(src),
                                false,
                            )
                        }) =>
                {
                    // "A land and a permanent spell of each permanent
                    // type": a land is the land played this way, a spell
                    // any of its permanent types (601.3; its controller
                    // chooses, `CastSpell::permanent_type`) not used yet
                    // with this permanent's permission (400.7: a new
                    // object, a new permission).
                    let permanent_types = if once_per_type {
                        let used = self
                            .object(src)
                            .map(|o| o.permanent_types_played_this_turn.as_slice())
                            .unwrap_or_default();
                        let land = card_types.contains(&crate::card::CardType::Land);
                        let types: Vec<crate::card::CardType> = card_types
                            .iter()
                            .copied()
                            .filter(|t| {
                                t.is_permanent_type()
                                    && (*t == crate::card::CardType::Land) == land
                                    && !used.contains(t)
                            })
                            .collect();
                        if types.is_empty() {
                            return None;
                        }
                        types
                    } else {
                        vec![]
                    };
                    Some(StaticPlay {
                        cast_only,
                        free,
                        permanent_types,
                        source: Some(src),
                        additional_costs,
                        life_for_mana_value,
                        exiled_instead_of_graveyard,
                        less,
                        once_each_turn: condition.as_ref().is_some_and(|c| c.once_each_turn()),
                        given_by,
                        as_though_flash: self.object(src).is_some_and(|o| {
                            self.active_statics(o)
                                .contains(&StaticAbility::CastThisWayAsThoughFlash)
                        }),
                    })
                }
                _ => None,
            })
            .collect()
    }

    /// Rules 602.5 / 101.2: whether an effect prohibits `player` from
    /// activating `ability` of `source`: "activated abilities of [sources]
    /// can't be activated [unless they're mana abilities]", "[with {T} in
    /// their costs]", "your opponents can't activate abilities of ...", or
    /// a resolved effect's "its activated abilities can't be activated".
    pub fn activation_prohibited(
        &self,
        source: ObjectId,
        player: PlayerId,
        ability: &crate::ability::ActivatedAbility,
    ) -> bool {
        let _layers = self.layer_session();
        let taps = ability.costs.contains(&crate::ability::Cost::Tap);
        // Whether `r` says so of `ability`, and of which activators.
        let prohibits = |r: &Restriction| match r {
            Restriction::AbilitiesCantBeActivated {
                tap_cost_only,
                activators,
                abilities,
            } if (taps || !tap_cost_only) && abilities.covers(ability) => Some(*activators),
            _ => None,
        };
        self.static_sources().any(|src| {
            let you = Asker::new(src.controller, Some(src.id));
            self.active_statics(src).iter().any(|st| {
                // Rules 613.10 / 702.5d: given to other players
                // ("enchanted player can't activate abilities ...").
                let (st, given_to) = match st {
                    StaticAbility::ForPlayers { players, ability } => (&**ability, Some(*players)),
                    st => (st, None),
                };
                let StaticAbility::Restriction {
                    filter,
                    restriction,
                } = st
                else {
                    return false;
                };
                prohibits(restriction).is_some_and(|who| match given_to {
                    Some(players) => targets::player_is(self, players, player, you),
                    None => Self::who_ok(who, player, src.controller),
                }) && targets::prohibition_source_matches(self, filter, source, you)
            })
        })
    }

    /// Rules 601.3 / 101.2: whether an effect says `card` can't be cast
    /// ("spells with the chosen name can't be cast").
    pub fn cant_be_cast(&self, card: ObjectId) -> bool {
        let _layers = self.layer_session();
        self.static_sources().any(|src| {
            self.active_statics(src).iter().any(|st| {
                matches!(st, StaticAbility::CantBeCast { spells }
                    if targets::matches_ignoring_zone(self, spells, card, Asker::new(src.controller, Some(src.id))))
            })
        })
    }

    /// Rules 724.1a / 724.9: who controls `player` now (themselves, if an
    /// effect gave them that), and since when: of several effects, the last
    /// one created is the one that works.
    fn player_controller(&self, player: PlayerId) -> Option<(PlayerId, u64)> {
        // Most positions have no such effect: then nothing is worked out.
        let searching = self.searching == Some(player);
        let controlled = |st: &StaticAbility| match st {
            StaticAbility::Controlled => true,
            StaticAbility::ControlledWhileSearching => searching,
            _ => false,
        };
        self.player_statics_with_sources(player, controlled)
            .into_iter()
            .next_back()
            .map(|(_, by, source)| {
                let since = source.and_then(|id| self.object(id));
                (by, since.map_or(0, |o| o.timestamp))
            })
    }

    /// Rule 724.5: who makes the choices and decisions `player` is allowed
    /// or told to make: the player controlling them, or themselves. The
    /// actions, the decisions (`Decision::player`) and priority all name
    /// `player`: only who chooses differs. Conceding is always `player`'s
    /// own (724.6).
    ///
    /// When two players control each other (one has the other they control
    /// cast Word of Command), the one who got control first makes every
    /// choice: the other's choices, those for the first player among them,
    /// were theirs already.
    pub fn decides_for(&self, player: PlayerId) -> PlayerId {
        let _layers = self.layer_session();
        match self.player_controller(player) {
            Some((by, since)) if by != player => match self.player_controller(by) {
                Some((back, earlier)) if back == player && earlier < since => player,
                _ => by,
            },
            _ => player,
        }
    }

    /// The other players `player` controls (rule 724).
    pub(crate) fn players_controlled_by(&self, player: PlayerId) -> Vec<PlayerId> {
        self.players_in_game()
            .filter(|p| *p != player)
            .filter(|p| {
                self.player_controller(*p)
                    .is_some_and(|(by, _)| by == player)
            })
            .collect()
    }

    /// Rule 400.11b: the cards `player` owns outside the game, for an effect
    /// that has them choose one. Rule 724.4: whoever controls them doesn't
    /// see those cards, so none can be chosen then.
    pub(crate) fn outside_to_choose(&self, player: PlayerId) -> &[CardDefinition] {
        match self.player_controller(player) {
            Some((by, _)) if by != player => &[],
            _ => &self.player(player).sideboard,
        }
    }

    /// Whether `player` plays with the top card of their library revealed
    /// (to everyone, rule 401.6).
    pub fn top_card_revealed(&self, player: PlayerId) -> bool {
        let _layers = self.layer_session();
        self.player_has(player, |st| {
            matches!(st, StaticAbility::PlayWithTopCardRevealed)
        })
    }

    /// Rule 401.5: whether `player` may look at the top card of their library.
    pub fn may_look_at_top_of_library(&self, player: PlayerId) -> bool {
        let _layers = self.layer_session();
        self.player_has(player, |st| {
            matches!(st, StaticAbility::MayLookAtTopOfLibrary)
        })
    }

    /// The activated and triggered abilities on the stack, the one that's
    /// resolving among them (rule 608.2n).
    pub(crate) fn abilities_on_stack(&self) -> impl Iterator<Item = &crate::stack::StackEntry> {
        self.stack
            .iter()
            .chain(self.resolving_ability.as_deref())
            .filter(|e| e.ability_id.is_some())
    }

    /// The ability with this `ability_id`, on the stack or as it last existed
    /// there (rule 608.2h), for its name.
    pub(crate) fn ability_known(&self, id: ObjectId) -> Option<&crate::stack::StackEntry> {
        self.ability_on_stack(id)
            .or_else(|| (self.left_stack.iter().rev()).find(|e| e.ability_id == Some(id)))
    }

    /// The one with this `ability_id`.
    pub(crate) fn ability_on_stack(&self, id: ObjectId) -> Option<&crate::stack::StackEntry> {
        self.abilities_on_stack().find(|e| e.ability_id == Some(id))
    }

    /// Rule 115: every legal target for `spec`, chosen by `chooser` for a
    /// spell or ability of `source` (for clients building a target picker).
    /// A fresh object id for an ability put on the stack (rule 113.2).
    pub(crate) fn new_stack_ability_id(&mut self) -> ObjectId {
        let id = ObjectId(self.next_object_id);
        self.next_object_id += 1;
        id
    }

    /// Rule 601.2c: whether `player` may choose `target` as they cast
    /// `card` (the spell `source`): "you can't choose [something] as this
    /// spell's target as you cast it" (`StaticAbility::CastTargetRestriction`)
    /// limits only the targets announced then.
    pub fn allowed_as_cast_target(
        &self,
        card: &CardDefinition,
        target: &Target,
        player: PlayerId,
        source: ObjectId,
    ) -> bool {
        let Target::Object(id) = target else {
            return true;
        };
        card.abilities.iter().all(|a| match a {
            Ability::Static(StaticAbility::CastTargetRestriction { allowed }) => {
                targets::object_matches(self, allowed, *id, Asker::new(player, Some(source)))
            }
            _ => true,
        })
    }

    /// Rule 601.2d: the total a divided `spec` divides, as it would be
    /// computed now for `controller`'s spell or ability of `source` (with
    /// the X on `source`, 601.2b), for clients building a target picker.
    pub fn divided_total(
        &self,
        spec: &TargetSpec,
        controller: PlayerId,
        source: Option<ObjectId>,
    ) -> Option<u32> {
        let total = spec.divided_total()?;
        let source = source.unwrap_or(ObjectId(u32::MAX));
        let mut ctx = ResolutionContext::new(controller, source);
        ctx.x = self.object(source).map_or(0, |o| o.x);
        Some(crate::engine::resolve::amount(self, &ctx, &total).max(0) as u32)
    }

    /// What a client asks targets for, by where `source` is: a spell unless
    /// it's a permanent, whose ability is the one waiting for its targets
    /// (rule 603.3d), or else an activated one.
    pub(crate) fn targeting_with(&self, source: Option<ObjectId>) -> TargetedBy {
        let of_permanent = source
            .and_then(|id| self.object(id))
            .is_none_or(|o| o.zone == Zone::Battlefield);
        match &self.pending {
            Some(Decision::TriggerTargets { .. }) => TargetedBy::TriggeredAbility,
            _ if of_permanent => TargetedBy::ActivatedAbility,
            _ => TargetedBy::Spell,
        }
    }

    /// The legal choices for `spec`, for a spell `source` when it isn't a
    /// permanent (a card being cast or a spell on the stack) and for an
    /// ability of `source` when it is; `legal_targets_for` says which.
    pub fn legal_targets(
        &self,
        spec: &TargetSpec,
        chooser: PlayerId,
        source: Option<ObjectId>,
    ) -> Vec<Target> {
        let by_what = self.targeting_with(source);
        self.legal_targets_for(spec, chooser, source, by_what)
    }

    /// Rule 601.2c: whether `targets` (one per spec in order, a divided
    /// spec's target listed once per unit) are legal together for `specs`
    /// of `chooser`'s spell or ability of `source`: each target legal given
    /// the ones chosen before it ("controlled by the same opponent"), and
    /// the relations between them ("controlled by different players", rule
    /// 115.3's "the same object only once per target"), as casting or
    /// activating checks them; for clients looking for a legal choice.
    pub fn targets_legal(
        &self,
        specs: &[TargetSpec],
        targets: &[Target],
        chooser: PlayerId,
        source: Option<ObjectId>,
    ) -> bool {
        let by_what = self.targeting_with(source);
        targets::validate_targets(self, specs, targets, chooser, source, by_what).is_ok()
    }

    /// The legal choices for `spec`, for a spell (`by_what`: `source` is
    /// the spell) or for an ability of `source` (rule 115.1: some effects
    /// restrict only one of them, "can't be the target of spells").
    pub fn legal_targets_for(
        &self,
        spec: &TargetSpec,
        chooser: PlayerId,
        source: Option<ObjectId>,
        by_what: TargetedBy,
    ) -> Vec<Target> {
        // Rule 601.2c: a spec described by an earlier target lists what
        // any choice of it allows.
        let by = Asker::new(chooser, source).choosing(ChosenTargets::NotYet);
        self.legal_targets_given(spec, by, by_what)
    }

    /// `legal_targets_for`, given the targets chosen before it (rule 601.2c:
    /// `Asker::targets`).
    pub(crate) fn legal_targets_given(
        &self,
        spec: &TargetSpec,
        by: Asker,
        by_what: TargetedBy,
    ) -> Vec<Target> {
        let _layers = self.layer_session();
        let players = self
            .players
            .iter()
            .map(|p| Target::Player(p.id))
            .filter(|t| targets::is_legal_target(self, spec, *t, by, by_what));
        let objects = self
            .objects
            .keys()
            .copied()
            .chain(self.abilities_on_stack().filter_map(|e| e.ability_id))
            .map(Target::Object)
            .filter(|t| targets::is_legal_target(self, spec, *t, by, by_what));
        players.chain(objects).collect()
    }

    /// Every object matching `filter` as seen by `chooser` for an ability of
    /// `source` (for clients offering cost choices, such as what to
    /// sacrifice for rule 118.8's additional costs). Unlike
    /// `legal_targets`, nothing about targeting (hexproof, shroud) applies.
    pub fn objects_matching(
        &self,
        filter: &crate::target::ObjectFilter,
        chooser: PlayerId,
        source: Option<ObjectId>,
    ) -> Vec<ObjectId> {
        let _layers = self.layer_session();
        self.objects
            .keys()
            .copied()
            .filter(|id| targets::object_matches(self, filter, *id, Asker::new(chooser, source)))
            .collect()
    }

    /// Rule 402.2: the player's maximum hand size (seven, unless an effect
    /// says otherwise), or none.
    pub fn max_hand_size(&self, player: PlayerId) -> Option<usize> {
        let _layers = self.layer_session();
        // Rules 402.2 / 613.11: "your maximum hand size is N", "you have
        // no maximum hand size" and "is reduced by N" apply in timestamp
        // order, each to the result of those before it; N is computed for
        // the ability's controller and source (613.10).
        let mut size = Some(7i64);
        let about_it = |st: &StaticAbility| {
            matches!(
                st,
                StaticAbility::NoMaximumHandSize
                    | StaticAbility::MaximumHandSize(_)
                    | StaticAbility::MaximumHandSizeChange(_)
            )
        };
        for (st, controller, source) in &self.player_statics_with_sources(player, about_it) {
            size = match st {
                StaticAbility::NoMaximumHandSize => None,
                StaticAbility::MaximumHandSize(n) => {
                    Some(self.evaluate_amount(n, *controller, *source) as i64)
                }
                StaticAbility::MaximumHandSizeChange(n) => {
                    size.map(|size| size + self.evaluate_amount(n, *controller, *source) as i64)
                }
                _ => size,
            };
        }
        size.map(|size| size.max(0) as usize)
    }

    /// Rule 113.1b: the abilities `player` has ("you have hexproof",
    /// `StaticAbility::YouHave`), each with the object whose static ability
    /// gives it (its "this").
    pub fn player_abilities(&self, player: PlayerId) -> Vec<(ObjectId, Ability)> {
        let _layers = self.layer_session();
        self.static_sources()
            .filter(|o| o.controller == player)
            .flat_map(|o| {
                self.active_statics(o)
                    .into_iter()
                    .filter_map(move |st| match st {
                        StaticAbility::YouHave(a) => Some((o.id, *a)),
                        _ => None,
                    })
            })
            .collect()
    }

    /// Rule 702.11c: "You have hexproof".
    pub fn player_has_hexproof(&self, player: PlayerId) -> bool {
        self.player_abilities(player)
            .iter()
            .any(|(_, a)| matches!(a, Ability::Keyword(crate::ability::Keyword::Hexproof)))
    }

    /// Rule 119.7: whether `player` can't gain life ("players can't gain
    /// life", "their life total can't change").
    pub fn cant_gain_life(&self, player: PlayerId) -> bool {
        self.player_cant(player, |event| match event {
            ProposedEvent::LifeGained { who, .. } => Some(*who),
            _ => None,
        })
    }

    /// Rules 101.2 / 119.4b: whether players can't pay life for the cost of
    /// a spell or an activated ability that isn't a mana ability, or, with
    /// `mana_ability`, of a mana ability
    /// (`StaticAbility::PlayersCantPayForCosts`).
    pub fn players_cant_pay_life_for_costs(&self, mana_ability: bool) -> bool {
        if !self.could_have_static(
            |st| matches!(st, StaticAbility::PlayersCantPayForCosts { life, .. } if *life),
        ) {
            return false;
        }
        let _layers = self.layer_session();
        self.static_sources().any(|o| {
            self.active_statics(o).iter().any(|st| match st {
                StaticAbility::PlayersCantPayForCosts {
                    life,
                    mana_abilities,
                    ..
                } => *life && (!mana_ability || *mana_abilities),
                _ => false,
            })
        })
    }

    /// Rules 101.2 / 118.3: what players can't sacrifice to pay the cost of
    /// a spell or an activated ability that isn't a mana ability, or, with
    /// `mana_ability`, of a mana ability (`StaticAbility::PlayersCantPayForCosts`),
    /// each with the controller and source of the ability saying so.
    pub(crate) fn cant_sacrifice_for_costs(
        &self,
        mana_ability: bool,
    ) -> Vec<(crate::target::ObjectFilter, PlayerId, ObjectId)> {
        let mut out = vec![];
        if !self.could_have_static(|st| {
            matches!(
                st,
                StaticAbility::PlayersCantPayForCosts {
                    sacrifice: Some(_),
                    ..
                }
            )
        }) {
            return out;
        }
        let _layers = self.layer_session();
        for o in self.static_sources() {
            for st in self.active_statics(o) {
                if let StaticAbility::PlayersCantPayForCosts {
                    sacrifice: Some(filter),
                    mana_abilities,
                    ..
                } = st
                    && (!mana_ability || mana_abilities)
                {
                    out.push((filter.clone(), o.controller, o.id));
                }
            }
        }
        out
    }

    /// Rule 119.8: whether `player` can't lose life, nor pay any ("your life
    /// total can't change").
    pub fn cant_lose_life(&self, player: PlayerId) -> bool {
        self.player_cant(player, |event| match event {
            ProposedEvent::LifeLost {
                who,
                from_damage: false,
            } => Some(*who),
            _ => None,
        })
    }

    /// Rules 120.3a / 101.2: whether damage doesn't cause `player` to lose
    /// life.
    pub(crate) fn damage_costs_no_life(&self, player: PlayerId) -> bool {
        self.player_cant(player, |event| match event {
            ProposedEvent::LifeLost { who, .. } => Some(*who),
            _ => None,
        })
    }

    /// The static abilities of a permanent that currently apply: rule 604.2,
    /// with "as long as" conditions (611.3a) unwrapped when they hold.
    pub(crate) fn active_statics(&self, src: &GameObject) -> ActiveStatics {
        // Nothing to compute for an object that can't have any (most lands
        // and creatures): no static printed, and none can be granted.
        let printed = src
            .card
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Static(_)));
        if !printed && !crate::layers::statics_may_be_granted(self, Self::statics_may_be_granted) {
            return ActiveStatics::default();
        }
        let Some(card) = self.characteristics_arc(src.id) else {
            return ActiveStatics::default();
        };
        // An "as long as" may look through the whole board: once is enough
        // while the state can't change.
        let conditional =
            |a: &Ability| matches!(a, Ability::Static(StaticAbility::Conditional { .. }));
        if card.abilities.iter().any(conditional)
            && self.object(src.id).is_some_and(|o| std::ptr::eq(o, src))
        {
            return crate::layers::active_statics_once(self, src.id, || {
                self.active_statics_among(src, card)
            });
        }
        self.active_statics_among(src, card)
    }

    /// Those of `card`'s static abilities that apply now, `card` being what
    /// the permanent `src` is.
    fn active_statics_among(&self, src: &GameObject, card: Arc<CardDefinition>) -> ActiveStatics {
        let active = |a: &Ability| {
            let Ability::Static(st) = a else { return false };
            src.static_functions_here(a)
                && match self.functioning(src, st) {
                    // Rule 116.2d: not while the player it's about ignores it (each
                    // of them, when it's about each player).
                    Some(StaticAbility::MayIgnore { who, .. }) => self
                        .static_players(src, who)
                        .into_iter()
                        .any(|p| !self.ignores_effect_of(p, src.id)),
                    st => st.is_some(),
                }
        };
        let listed = card.abilities.iter().enumerate();
        let which = listed.filter(|(_, a)| active(a)).map(|(i, _)| i).collect();
        ActiveStatics {
            card: Some(card),
            which,
        }
    }

    /// Rule 611.3a: `st`, a static ability of `src`, without its "as long
    /// as" if that holds; `None` if it doesn't.
    fn functioning<'a>(
        &self,
        src: &GameObject,
        st: &'a StaticAbility,
    ) -> Option<&'a StaticAbility> {
        match st {
            StaticAbility::Conditional { condition, ability } => {
                crate::engine::resolve::condition_holds(
                    self,
                    condition,
                    src.controller,
                    Some(src.id),
                    src.kicked,
                )
                .then_some(&**ability)
            }
            st => Some(st),
        }
    }

    /// The players `who` names in a static ability of `src`.
    fn static_players(&self, src: &GameObject, who: &crate::effect::PlayerRef) -> Vec<PlayerId> {
        let ctx = ResolutionContext::new(src.controller, src.id);
        crate::engine::resolve::players(self, &ctx, *who)
    }

    /// Rule 116.2d: the players who may pay to ignore the effect of `src`'s
    /// `MayIgnore` abilities now and don't yet, each with the costs.
    fn ignorable(&self, src: &GameObject) -> Vec<(PlayerId, Vec<crate::ability::Cost>)> {
        if !self.could_have_static(|st| matches!(st, StaticAbility::MayIgnore { .. })) {
            return vec![];
        }
        let Some(chars) = self.characteristics_arc(src.id) else {
            return vec![];
        };
        for a in chars.abilities.iter() {
            if !src.static_functions_here(a) {
                continue;
            }
            let Ability::Static(st) = a else { continue };
            if let Some(StaticAbility::MayIgnore { who, costs, .. }) = self.functioning(src, st) {
                return self
                    .static_players(src, who)
                    .into_iter()
                    .filter(|p| !self.ignores_effect_of(*p, src.id))
                    .map(|p| (p, costs.clone()))
                    .collect();
            }
        }
        vec![]
    }

    /// Whether some object could have a static ability matching `pred`
    /// now: printed on a permanent or emblem, or something could grant it
    /// (a superset of what the layers would give them, found without
    /// computing them). Lets scans for a kind of static ability skip the
    /// layers when there can be none.
    pub(crate) fn could_have_static(&self, pred: impl Fn(&StaticAbility) -> bool) -> bool {
        self.could_have_static_asked(&pred)
    }

    fn could_have_static_asked(&self, pred: AsksStatic) -> bool {
        self.static_sources().any(|o| {
            o.lists_static(pred)
                // Rule 701.60c: what the suspected designation gives.
                || (o.suspected
                    && crate::mechanics::suspect::abilities()
                        .iter()
                        .any(|a| a.says_static(pred)))
        }) || self.granted_abilities().any(|a| a.says_static(pred))
            // Rule 612.6: "has the full text of the top card of your
            // graveyard".
            || self
                .players
                .iter()
                .filter_map(|p| self.object(*p.graveyard.last()?))
                .any(|top| top.lists_static(pred))
                && self.static_sources().any(|o| {
                    o.lists_static(&|st| {
                        matches!(st, StaticAbility::HasFullTextOfTopGraveyardCard { .. })
                    })
                })
    }

    /// Whether some effect could give an object a static ability it
    /// doesn't have printed (see `could_have_static`).
    fn statics_may_be_granted(&self) -> bool {
        fn grants(st: &StaticAbility) -> bool {
            match st {
                StaticAbility::Conditional { ability, .. } => grants(ability),
                StaticAbility::GrantAbility { ability, .. } => {
                    matches!(**ability, Ability::Static(_))
                }
                StaticAbility::SetCharacteristics { changes, .. } => changes
                    .add_abilities
                    .iter()
                    .any(|a| matches!(a, Ability::Static(_))),
                _ => false,
            }
        }
        self.static_sources().any(|o| {
            o.chosen_copy_values.is_some()
                // Rule 701.60c: the suspected designation gives a static
                // ability.
                || o.suspected
                || o.card
                    .abilities
                    .iter()
                    .any(|a| matches!(a, Ability::Static(st) if grants(st)))
        }) || self
            .granted_abilities()
            .any(|a| matches!(a, Ability::Static(_)))
    }

    /// Whether a resolved effect gives some object an ability.
    pub(crate) fn has_granted_abilities(&self) -> bool {
        self.granted_abilities().next().is_some()
    }

    /// Abilities that resolved effects give objects (rules 611.2c, 611.2e,
    /// 611.2f).
    pub(crate) fn granted_abilities(&self) -> impl Iterator<Item = &Ability> + '_ {
        let effects = self.continuous_effects.iter().flat_map(|e| match &e.kind {
            ContinuousEffectKind::GainAbility(a) => std::slice::from_ref(&**a),
            ContinuousEffectKind::Characteristics(c) => c.add_abilities.as_slice(),
            ContinuousEffectKind::RulesText { abilities, .. } => abilities.as_slice(),
            _ => &[],
        });
        let entering = self
            .entering_with
            .iter()
            .flat_map(|(_, c)| c.add_abilities.iter());
        let next_spell = self.next_spell_effects.iter().map(|(_, _, a)| a);
        effects.chain(entering).chain(next_spell)
    }

    /// Whether the object currently has a keyword: printed (rule 113.3) or
    /// granted, and not removed (layer 6, rule 613.1f).
    pub fn has_keyword(&self, id: ObjectId, keyword: Keyword) -> bool {
        self.characteristics_arc(id)
            .is_some_and(|c| c.has_printed_keyword(keyword))
    }

    /// Every restriction and requirement that applies to the permanent
    /// (rules 508.1c-d, 509.1b-c, 502.3, 701.26b), each with the player and
    /// object its filters are judged for ("you", "this"): from static
    /// abilities (`StaticAbility::Restriction`) and from resolved effects
    /// (`Effect::rule_about`). Rule 613.11: such effects on
    /// game rules apply after every other continuous effect: the filters see
    /// the permanent's final characteristics.
    pub(crate) fn restrictions_of(
        &self,
        id: ObjectId,
    ) -> Vec<(Restriction, PlayerId, Option<ObjectId>)> {
        let _layers = self.layer_session();
        let mut out = vec![];
        for src in self.static_sources() {
            for a in self.active_statics(src).iter() {
                if let StaticAbility::Restriction {
                    filter,
                    restriction,
                } = a
                    && targets::object_matches(
                        self,
                        filter,
                        id,
                        Asker::new(src.controller, Some(src.id)),
                    )
                {
                    out.push((restriction.clone(), src.controller, Some(src.id)));
                }
            }
        }
        out
    }

    /// Whether a restriction matching `pred` applies to the permanent (see
    /// `restrictions_of`).
    pub(crate) fn restricted(&self, id: ObjectId, pred: impl Fn(&Restriction) -> bool) -> bool {
        self.restrictions_of(id).iter().any(|(r, _, _)| pred(r))
    }

    /// How many effects put such a requirement on `id`: each is a
    /// requirement of its own (rules 508.1d, 509.1c: the number of
    /// requirements obeyed counts).
    pub(crate) fn times_required(
        &self,
        id: ObjectId,
        pred: impl Fn(&Restriction) -> bool,
    ) -> usize {
        self.restrictions_of(id)
            .iter()
            .filter(|(r, _, _)| pred(r))
            .count()
    }

    /// Whether a "can't attack" or "can't attack or block" restriction
    /// applies (rule 508.1c).
    pub fn cant_attack(&self, id: ObjectId) -> bool {
        self.restricted(id, |r| {
            matches!(r, Restriction::CantAttackOrBlock | Restriction::CantAttack)
        })
    }

    /// Rule 508.1c: whether a "can't attack [you]" restriction forbids the
    /// creature to attack `defender`.
    pub fn cant_attack_player(&self, id: ObjectId, defender: PlayerId) -> bool {
        self.restrictions_of(id).iter().any(|(r, controller, _)| {
            matches!(r, Restriction::CantAttackPlayer { who, .. }
                if Self::who_ok(*who, defender, *controller))
        })
    }

    /// Rule 508.1d: the "attacks [a player] if able" requirements on the
    /// creature, each as a test of a defending player.
    pub fn attack_player_requirements(&self, id: ObjectId) -> Vec<(Who, PlayerId)> {
        self.restrictions_of(id)
            .into_iter()
            .filter_map(|(r, controller, _)| match r {
                Restriction::AttacksPlayerIfAble(who) => Some((who, controller)),
                _ => None,
            })
            .collect()
    }

    /// Rule 508.1c: the fewest "no more than N creatures can attack [this]
    /// each combat" restrictions allow, if any apply.
    pub fn max_attackers_each_combat(&self, id: ObjectId) -> Option<u32> {
        self.restrictions_of(id)
            .into_iter()
            .filter_map(|(r, _, _)| match r {
                Restriction::MaxAttackersEachCombat(n) => Some(n),
                _ => None,
            })
            .min()
    }

    /// Rule 509.1b: the fewest "can't be blocked by more than N creatures"
    /// restrictions allow, if any apply.
    pub fn max_blockers(&self, id: ObjectId) -> Option<u32> {
        self.restrictions_of(id)
            .into_iter()
            .filter_map(|(r, _, _)| match r {
                Restriction::MaxBlockers(n) => Some(n),
                _ => None,
            })
            .min()
    }

    /// Rule 509.1b: the most "can't be blocked except by N or more
    /// creatures" restrictions require, if any apply.
    pub fn min_blockers(&self, id: ObjectId) -> Option<u32> {
        self.restrictions_of(id)
            .into_iter()
            .filter_map(|(r, _, _)| match r {
                Restriction::MinBlockers(n) => Some(n),
                _ => None,
            })
            .max()
    }

    /// "Attacks each combat if able", or "attacks this turn if able" and it
    /// hasn't yet (508.1d).
    pub fn must_attack(&self, id: ObjectId) -> bool {
        self.restricted(id, |r| matches!(r, Restriction::AttacksEachCombatIfAble))
            || !self.attacks_owed_this_turn(id).is_empty()
    }

    /// Rule 508.1d: the "attacks [a player] this turn if able" requirements
    /// the creature hasn't met since they began, each with the players it
    /// asks for, if it does.
    pub(crate) fn attacks_owed_this_turn(&self, id: ObjectId) -> Vec<Option<(Who, PlayerId)>> {
        self.restrictions_of(id)
            .into_iter()
            .filter_map(|(r, controller, _)| match r {
                Restriction::AttacksThisTurnIfAble { whom, since } => {
                    Some((whom.map(|w| (w, controller)), since.unwrap_or(0)))
                }
                _ => None,
            })
            .filter(|(whom, since)| {
                !crate::engine::targets::attacked_since(self, id, *since, |p| {
                    whom.is_none_or(|(who, controller)| {
                        p.is_some_and(|p| Self::who_ok(who, p, controller))
                    })
                })
            })
            .map(|(whom, _)| whom)
            .collect()
    }

    /// Rule 509.1a as modified by "can block an additional creature each
    /// combat": how many attackers this creature may block.
    /// "Can block any number of creatures" lifts the limit.
    pub fn max_blocks(&self, id: ObjectId) -> usize {
        let restrictions = self.restrictions_of(id);
        if restrictions
            .iter()
            .any(|(r, _, _)| matches!(r, Restriction::BlockAnyNumber))
        {
            return usize::MAX;
        }
        1 + restrictions
            .into_iter()
            .map(|(r, controller, source)| match r {
                Restriction::BlockAdditional(k) => {
                    self.evaluate_amount(&k, controller, source).max(0) as usize
                }
                _ => 0,
            })
            .sum::<usize>()
    }

    /// Whether it must be blocked if able (rule 509.1c).
    pub fn must_be_blocked(&self, id: ObjectId) -> bool {
        !self.must_be_blocked_by(id).is_empty()
    }

    /// Rule 509.1c: the "must be blocked [by a filter creature] if able"
    /// requirements on the attacker, each as a test of a would-be blocker.
    pub fn must_be_blocked_by(
        &self,
        id: ObjectId,
    ) -> Vec<(crate::target::ObjectFilter, PlayerId, Option<ObjectId>)> {
        self.restrictions_of(id)
            .into_iter()
            .filter_map(|(r, controller, source)| match r {
                Restriction::MustBeBlockedByIfAble(f) => Some((f, controller, source)),
                _ => None,
            })
            .collect()
    }

    /// "Doesn't untap during its controller's untap step" (502.3: effects
    /// can keep permanents from untapping).
    ///
    /// Rule 611.2a: "during [a player's] next untap step" says nothing of
    /// another player's untap step, though that comes first.
    pub fn doesnt_untap(&self, id: ObjectId) -> bool {
        let ap = self.turn.active_player;
        let of_another = |holder: ObjectId| {
            self.continuous_effects.iter().any(|e| {
                e.kind == ContinuousEffectKind::PlayerAbilities { holder }
                    && matches!(
                        e.duration,
                        Duration::ThroughNextUntapStep(Some(p))
                            | Duration::ThroughNextUntapSteps { player: Some(p), .. }
                            if p != ap
                    )
            })
        };
        self.restrictions_of(id).iter().any(|(r, _, source)| {
            matches!(r, Restriction::DoesntUntap) && !source.is_some_and(of_another)
        })
    }

    /// "Can't become untapped" (rules 701.26b, 101.2).
    pub fn cant_become_untapped(&self, id: ObjectId) -> bool {
        self.restricted(id, |r| matches!(r, Restriction::CantBecomeUntapped))
    }

    /// "Can't phase out" (rules 702.26b, 101.2).
    pub fn cant_phase_out(&self, id: ObjectId) -> bool {
        self.restricted(id, |r| matches!(r, Restriction::CantPhaseOut))
    }

    /// Rules 301.5c / 701.3a: whether the Equipment `what` may be attached
    /// to `to` as far as its "can be attached only to [filter]" abilities
    /// say (`StaticAbility::AttachOnlyTo`).
    pub(crate) fn attach_only_to_allows(&self, what: ObjectId, to: ObjectId) -> bool {
        let Some(obj) = self.object(what) else {
            return true;
        };
        let _layers = self.layer_session();
        // Rule 301.5c: "can't be equipped".
        if self.restricted(to, |r| matches!(r, Restriction::CantBeEquipped)) {
            return false;
        }
        self.active_statics(obj).iter().all(|st| match st {
            StaticAbility::AttachOnlyTo(filter) => {
                targets::object_matches(self, filter, to, Asker::new(obj.controller, Some(what)))
            }
            _ => true,
        })
    }

    /// Rules 702.17b / 509.1b: `blocker` "can block [attackers] as though
    /// it had reach", and `attacker` is one of them.
    pub fn blocks_as_though_reach(&self, blocker: ObjectId, attacker: ObjectId) -> bool {
        let _layers = self.layer_session();
        self.restrictions_of(blocker)
            .iter()
            .any(|(r, controller, source)| {
                matches!(r, Restriction::BlockAsThoughReach(attackers)
                    if targets::object_matches(self, attackers, attacker, Asker::new(*controller, *source)))
            })
    }

    /// "Can't be blocked by [filter]" (509.1b) on the attacker, and "can't
    /// block [filter]" on the blocker: may `blocker` block `attacker`?
    pub fn cant_be_blocked_by(&self, attacker: ObjectId, blocker: ObjectId) -> bool {
        let _layers = self.layer_session();
        self.restrictions_of(attacker)
            .iter()
            .any(|(r, controller, source)| {
                matches!(r, Restriction::CantBeBlockedBy(blockers)
                    if targets::object_matches(self, blockers, blocker, Asker::new(*controller, *source)))
            })
            || self
                .restrictions_of(blocker)
                .iter()
                .any(|(r, controller, source)| {
                    matches!(r, Restriction::CantBlockCreatures(attackers)
                        if targets::object_matches(self, attackers, attacker, Asker::new(*controller, *source)))
                })
    }

    /// Rule 603.2-style "who": whether `player` is who a static ability's
    /// event is about, relative to the ability's controller.
    pub(crate) fn who_ok(who: Who, player: PlayerId, controller: PlayerId) -> bool {
        match who {
            Who::You => player == controller,
            Who::Opponent => player != controller,
            Who::Any => true,
            Who::Player(p) => player == p,
            // Bound to `Player` for its source first (`Who::for_source`);
            // unbound, it names no one.
            Who::TargetPlayer(_) | Who::EnchantedPlayer => false,
        }
    }

    /// Rules 107.4f / 118.13: the colors `player` may pay 2 life for rather
    /// than a mana of, in any cost (`StaticAbility::PayLifeForMana`).
    pub fn life_for_mana(&self, player: PlayerId) -> Vec<crate::mana::Color> {
        self.player_statics(player, |st| matches!(st, StaticAbility::PayLifeForMana(_)))
            .into_iter()
            .filter_map(|st| match st {
                StaticAbility::PayLifeForMana(color) => Some(color),
                _ => None,
            })
            .collect()
    }

    /// The active static abilities that are `wanted`, of every permanent
    /// `player` controls, and those other permanents' `ForPlayers` abilities
    /// give `player`. Rule 613.10: effects on players ("you have hexproof")
    /// come from these, read after the objects' characteristics are
    /// determined.
    pub(crate) fn player_statics(
        &self,
        player: PlayerId,
        wanted: impl Fn(&StaticAbility) -> bool,
    ) -> Vec<StaticAbility> {
        self.player_statics_with_sources(player, wanted)
            .into_iter()
            .map(|(st, _, _)| st)
            .collect()
    }

    /// Whether `player` has a static ability that is `wanted`
    /// (`player_statics`).
    pub(crate) fn player_has(
        &self,
        player: PlayerId,
        wanted: impl Fn(&StaticAbility) -> bool,
    ) -> bool {
        !self.player_statics_with_sources(player, wanted).is_empty()
    }

    /// `player_statics`, each with the controller of the ability that
    /// gives it and its source (for amounts it computes, 613.10), in
    /// timestamp order.
    pub(crate) fn player_statics_with_sources(
        &self,
        player: PlayerId,
        wanted: impl Fn(&StaticAbility) -> bool,
    ) -> Vec<(StaticAbility, PlayerId, Option<ObjectId>)> {
        self.player_statics_asked(player, &wanted)
    }

    fn player_statics_asked(
        &self,
        player: PlayerId,
        wanted: AsksStatic,
    ) -> Vec<(StaticAbility, PlayerId, Option<ObjectId>)> {
        if !self.could_have_static_asked(wanted) {
            return vec![];
        }
        let _layers = self.layer_session();
        let mut statics = vec![];
        for o in self.static_sources() {
            for st in self.active_statics(o).iter() {
                match st {
                    // Rule 613.10: an effect on other players ("your
                    // opponents play with their hands revealed", "the
                    // chosen player's maximum hand size is four").
                    StaticAbility::ForPlayers { players, ability } => {
                        if wanted(ability)
                            && targets::player_is(
                                self,
                                *players,
                                player,
                                Asker::new(o.controller, Some(o.id)),
                            )
                        {
                            statics.push((
                                o.timestamp,
                                (**ability).clone(),
                                o.controller,
                                Some(o.id),
                            ));
                        }
                    }
                    st if o.controller == player && wanted(st) => {
                        statics.push((o.timestamp, st.clone(), o.controller, Some(o.id)))
                    }
                    _ => {}
                }
            }
        }
        // Rule 613.7: in timestamp order (a permanent's static abilities have
        // its timestamp, 613.7a; a resolved effect's is when it was created,
        // 613.7b), so "the most recent" is the last.
        statics.sort_by_key(|(timestamp, ..)| *timestamp);
        statics
            .into_iter()
            .map(|(_, st, controller, source)| (st, controller, source))
            .collect()
    }

    /// Rules 122.1 / 122.6: `by` puts `n` counters of `kind` on `player`
    /// (poison, 122.1f; energy, 107.14: "you get {E}"; 122.6: the
    /// controller of the effect or of the infect source, 120.3b), unless
    /// they can't get counters (122.1f: "you can't get poison
    /// counters"); replacement effects may change
    /// how many (614.1a). Returns how many were put.
    pub(crate) fn give_player_counters(
        &mut self,
        player: PlayerId,
        kind: &crate::object::CounterKind,
        n: u32,
        by: PlayerId,
    ) -> u32 {
        if n == 0
            || self.player_cant(player, |event| match event {
                ProposedEvent::CountersPut {
                    counter,
                    on_players: Some(who),
                    ..
                } if counter.as_ref().is_none_or(|c| c == kind) => Some(*who),
                _ => None,
            })
        {
            return 0;
        }
        let n = crate::engine::resolve::doubled_counters(
            self,
            Target::Player(player),
            player,
            by,
            kind,
            n,
            crate::engine::resolve::CountersFrom::Effect,
        );
        if n == 0 {
            return 0;
        }
        *self
            .player_mut(player)
            .counters
            .entry(kind.clone())
            .or_insert(0) += n;
        self.log(crate::i18n::msg!(
            "log-player-counters",
            player = self.player_arg(player),
            counters = crate::engine::log::counters(n, kind)
        ));
        // Rules 122.6 / 603.2: counters put on a player are an event
        // ("whenever you put one or more counters on a permanent or
        // player").
        let total = self.player(player).counter(kind);
        crate::engine::triggers::fire(
            self,
            crate::event::GameEvent::PlayerCountersPut {
                player,
                counter: kind.clone(),
                count: n,
                by,
                total,
            },
        );
        n
    }

    /// Objects whose static abilities apply: permanents and emblems
    /// (rule 114.1: an emblem's abilities function in the command zone).
    /// Rule 405.6b: static abilities generate their effects continuously
    /// and never use the stack; lookups ask them each time. Rule 604.7: only
    /// objects that are there now; a static ability never uses last known
    /// information.
    /// Rule 113.6g: a spell too, when one of its static abilities says it
    /// works on the stack; the one resolving is there until it has finished
    /// (608.2n).
    pub fn static_sources(&self) -> impl Iterator<Item = &GameObject> + '_ {
        let spells = self
            .stack
            .iter()
            .filter_map(|entry| match entry.source {
                crate::stack::StackSource::Spell(id) => Some(id),
                _ => None,
            })
            .chain(self.resolving_spell_off_stack())
            .filter_map(|id| self.object(id))
            .filter(|o| o.has_static_working_on_the_stack());
        self.permanents()
            .chain(self.command_sources())
            .chain(spells)
    }

    /// Objects whose triggered abilities work as a permanent's do (rule
    /// 113.6): permanents, emblems (114.1), and the like, not a card in the
    /// command zone, whose abilities work there only when they say so.
    pub(crate) fn trigger_sources(&self) -> impl Iterator<Item = &GameObject> + '_ {
        self.static_sources()
            .filter(|o| !o.is_card_in_command_zone())
    }

    /// The resolving spell, once its entry has been taken from `stack`.
    pub(crate) fn resolving_spell_off_stack(&self) -> Option<ObjectId> {
        let id = self.resolving.as_ref().filter(|r| r.spell)?.source;
        let on_stack = self.object(id)?.zone == Zone::Stack;
        let listed = self
            .stack
            .iter()
            .any(|e| e.is_spell() && e.source_object() == id);
        (on_stack && !listed).then_some(id)
    }

    /// Rule 408.3: whether `object` is a card in the command zone, not an
    /// emblem, a dungeon or what stands for a player's abilities.
    pub fn card_in_command_zone(&self, object: ObjectId) -> bool {
        self.object(object)
            .is_some_and(GameObject::is_card_in_command_zone)
    }

    /// Rules 114.1 / 113.1b: the emblems and what stands for the abilities
    /// effects gave players, whose abilities function in the command zone
    /// (a player's only while the effect that gave them is in effect: not
    /// before "your next turn"). Rule 113.6b: a card there too, when one of
    /// its static abilities says it works there
    /// (`GameObject::static_functions_here`).
    pub(crate) fn command_sources(&self) -> impl Iterator<Item = &GameObject> + '_ {
        self.command
            .iter()
            .filter_map(|id| self.object(*id))
            .filter(|o| {
                !o.is_card_in_command_zone()
                    || o.card.abilities.iter().any(Ability::works_in_command_zone)
            })
            .filter(|o| {
                !o.gives_player_abilities
                    || self
                        .effect_giving(o)
                        .is_some_and(|e| e.duration.in_effect(self))
            })
    }

    /// The effect that gave a player the abilities `holder` stands for.
    pub(crate) fn effect_giving(&self, holder: &GameObject) -> Option<&ContinuousEffect> {
        if !holder.gives_player_abilities {
            return None;
        }
        self.continuous_effects
            .iter()
            .find(|e| e.kind == ContinuousEffectKind::PlayerAbilities { holder: holder.id })
    }

    /// Rule 305.2 / 305.2a: how many lands the player may play this turn.
    pub fn lands_allowed_per_turn(&self, player: PlayerId) -> u32 {
        let _layers = self.layer_session();
        let more = |st: &StaticAbility| {
            matches!(
                st,
                StaticAbility::AnyNumberOfLands
                    | StaticAbility::AdditionalLand
                    | StaticAbility::PlayersPlayAdditionalLand { .. }
            )
        };
        if !self.could_have_static(more) {
            return 1;
        }
        let own = self.player_statics(player, more);
        if own
            .iter()
            .any(|st| matches!(st, StaticAbility::AnyNumberOfLands))
        {
            return u32::MAX;
        }
        // "Each player may play an additional land", from any player's
        // permanent.
        let for_players = self
            .static_sources()
            .flat_map(|src| {
                self.active_statics(src)
                    .into_iter()
                    .map(move |st| (st, src.controller))
            })
            .filter(|(st, controller)| {
                matches!(st, StaticAbility::PlayersPlayAdditionalLand { who }
                    if Self::who_ok(*who, player, *controller))
            })
            .count() as u32;
        1 + for_players
            + own
                .iter()
                .filter(|st| matches!(st, StaticAbility::AdditionalLand))
                .count() as u32
    }

    /// "Can't block": from a resolved effect this turn, or a static ability
    /// (702.147a: decayed's included).
    pub fn cant_block(&self, id: ObjectId) -> bool {
        self.has_keyword(id, Keyword::Decayed)
            || self.restricted(id, |r| {
                matches!(r, Restriction::CantBlock | Restriction::CantAttackOrBlock)
            })
    }

    /// Rules 702.122a / 702.171a / 101.2: whether the permanent can't be
    /// tapped to pay a crew or saddle cost (`Restriction::CantTapFor`,
    /// "can't crew Vehicles").
    pub fn cant_tap_for(&self, id: ObjectId, cost: crate::ability::TapCost) -> bool {
        self.restricted(
            id,
            |r| matches!(r, Restriction::CantTapFor(c) if *c == cost),
        )
    }

    /// Rules 701.21a / 101.2: whether the permanent can't be sacrificed
    /// (`Restriction::CantBeSacrificed`): no instruction or cost sacrifices
    /// it, and it can't be chosen to be. Nor does an instruction of a spell or
    /// ability that can't cause its controller to sacrifice it.
    pub fn cant_be_sacrificed(&self, id: ObjectId) -> bool {
        self.restricted(id, |r| matches!(r, Restriction::CantBeSacrificed))
            || self.resolving_cant_cause(CausedAction::Sacrifice, id)
    }

    /// Rules 701.60a / 101.2: whether the permanent can't become suspected
    /// (`Restriction::CantBecomeSuspected`).
    pub fn cant_become_suspected(&self, id: ObjectId) -> bool {
        self.restricted(id, |r| matches!(r, Restriction::CantBecomeSuspected))
    }

    /// Rules 701.27a / 101.2: whether the permanent can't transform
    /// (`Restriction::CantTransform`).
    pub fn cant_transform(&self, id: ObjectId) -> bool {
        self.restricted(id, |r| matches!(r, Restriction::CantTransform))
    }

    /// Rules 708.7 / 101.2: whether the face-down permanent can't be turned
    /// face up (`Restriction::CantBeTurnedFaceUp`), by the special action
    /// or by an effect.
    pub fn cant_be_turned_face_up(&self, id: ObjectId) -> bool {
        self.restricted(id, |r| matches!(r, Restriction::CantBeTurnedFaceUp))
    }

    /// "Can't be blocked": from a resolved effect this turn, or a static ability.
    pub fn cant_be_blocked(&self, id: ObjectId) -> bool {
        self.restricted(id, |r| matches!(r, Restriction::CantBeBlocked))
    }

    pub fn is_creature(&self, id: ObjectId) -> bool {
        self.object(id).is_some_and(|o| {
            o.is_on_battlefield()
                && self
                    .characteristics_arc(o.id)
                    .is_some_and(|c| c.is_creature())
        })
    }

    // ----- internal helpers ---------------------------------------------

    pub(crate) fn new_object(
        &mut self,
        card: impl Into<std::sync::Arc<CardDefinition>>,
        owner: PlayerId,
        zone: Zone,
    ) -> ObjectId {
        let id = ObjectId(self.next_object_id);
        self.next_object_id += 1;
        self.insert_object(id, card.into(), owner, zone)
    }

    /// The object standing for an effect that only makes a rule
    /// (`Effect::rule_about`), in the command zone. It's numbered from the top, by
    /// timestamp, so that it changes no other object's number: recorded
    /// actions name those.
    pub(crate) fn new_rule_holder(&mut self, card: CardDefinition, player: PlayerId) -> ObjectId {
        let id = ObjectId(u32::MAX - self.next_timestamp as u32);
        self.insert_object(id, card.into(), player, Zone::Command)
    }

    pub(crate) fn insert_object(
        &mut self,
        id: ObjectId,
        card: std::sync::Arc<CardDefinition>,
        owner: PlayerId,
        zone: Zone,
    ) -> ObjectId {
        let flipped = card.is_bottom_half();
        let timestamp = self.next_timestamp;
        self.next_timestamp += 1;
        let zone_entered_turn = self.turn.number;
        self.objects.insert(
            id,
            GameObject {
                id,
                card,
                owner,
                controller: owner,
                base_controller: None,
                zone,
                tapped: false,
                damage: 0,
                damage_by_source: Default::default(),
                deathtouch_damage: false,
                counters: BTreeMap::new(),
                counter_timestamps: BTreeMap::new(),
                summoning_sick: true,
                attacking: None,
                blocking: vec![],
                blocked: false,
                banded_with: vec![],
                timestamp,
                kicked: false,
                kicked_with: 0,
                attached_to_player: None,
                attached_to: None,
                abilities_activated_this_turn: vec![],
                permission_used_this_turn: false,
                permanent_types_played_this_turn: vec![],
                exiled_with: vec![],
                exiled_until_leaves: vec![],
                exiled_by_ability_of: None,
                linked_objects: vec![],
                life_paid_on_entry: None,
                chosen_parity: None,
                chosen_direction: None,
                chosen_copy_values: None,
                noted_mana: None,
                noted_amount: vec![],
                noted_types: vec![],
                stored_results: vec![],
                cast: false,
                cast_from_hand: false,
                cast_from_graveyard: false,
                cast_when_sorcery_couldnt: false,
                held_as_cast: vec![],
                played_enters_tapped: false,
                put_onto_battlefield_tapped: false,
                put_onto_battlefield_enchanting: None,
                put_onto_battlefield_with: vec![],
                put_onto_battlefield_with_if: vec![],
                crafted_with: vec![],
                delved: vec![],
                exiled_to_escape: vec![],
                x: 0,
                triggers_fired_this_turn: vec![],
                triggers_fired_ever: vec![],
                done_once_this_turn: vec![],
                ability_resolutions_this_turn: vec![],
                zone_entered_turn,
                chosen_modes: vec![],
                chosen_modes_this_turn: vec![],
                chosen_cards: vec![],
                adapts_as_though_no_counters: false,
                previous_id: None,
                abilities_activated_ever: vec![],
                is_copy: false,
                embalmed: false,
                being_cycled: false,
                kept_targets: vec![],
                chosen_creature_type: None,
                second_chosen_type: None,
                chosen_color: None,
                second_chosen_color: None,
                chosen_name: None,
                second_chosen_name: None,
                earlier_chosen_names: vec![],
                chosen_secretly_by: None,
                chosen_anchor: None,
                words_chosen: vec![],
                chosen_card_type: None,
                chosen_player: None,
                player_chosen_secretly_by: None,
                last_targeted: None,
                protector: None,
                chosen_number: None,
                numbers_chosen: vec![],
                greatest_noted: None,
                venture_room: None,
                remembered: vec![],
                crewed_by: vec![],
                face_down: false,
                turned_up_to_play: false,
                face_down_as: None,
                flipped,
                plotted_turn: None,
                original_card: None,
                copiable_as_it_left: None,
                base_power_as_it_left: None,
                base_toughness_as_it_left: None,
                gives_player_abilities: false,
                emblem_from: None,
                origin: None,
                prepared: None,
                on_adventure: None,
                hidden_away: false,
                cast_from_zone: None,
                cast_by_its_permission: false,
                cast_by: None,
                land_played_by: None,
                spell_it_was: None,
                entered_from: None,
                already_attached: None,
                put_by: None,
                alternative_cost_paid: None,
                warped_turn: None,
                airbent: false,
                remembered_spell: None,
                is_remembered_spell: false,
                foretold_turn: None,
                was_foretold: false,
                exiled_by_madness: false,
                foretell_cost: None,
                dealt_combat_damage: false,
                dealt_damage: false,
                paired: None,
                created_by: None,
                class_level: None,
                unlocked: vec![],
                encoded: vec![],
                haunting: None,
                devoured: vec![],
                costs_paid: Default::default(),
                enters_attacking: None,
                mana_spent_to_cast: vec![],
                mana_spent_snow: vec![],
                mana_spent_on_x: vec![],
                mana_spent_sources: vec![],
                helped_by: None,
                suspected: false,
                sector: None,
                noted_card: None,
                goaded_as_it_left: vec![],
                alone_in_combat_as_it_left: false,
                harnessed: false,
                renowned: false,
                monstrous: false,
                ring_bearer_of: None,
                tribute_paid: false,
                bestowed: false,
                mutating: false,
                merged: None,
                solved: false,
                saddled: false,
                saddled_by: vec![],
                transformations: 0,
                attachments_when_left: vec![],
                attachment_ids_when_left: vec![],
                revealed: vec![],
                known_to: vec![],
                phased_out: None,
                melded: vec![],
            }
            .into(),
        );
        id
    }

    /// Power of the object now, or as it last existed on the battlefield
    /// (rules 608.2h / 113.7a: its characteristics then, layers applied),
    /// for "damage equal to its power" after it was sacrificed as a cost, or
    /// "its power" of a creature that died (found as the card it became,
    /// which is keyed to the same last known information).
    pub fn last_known_power(&self, id: ObjectId) -> Option<i32> {
        match self.last_known_info(id) {
            // Rule 208.3: a noncreature permanent had none.
            Some(lk) if lk.is_on_battlefield() && !lk.card.is_creature() => None,
            Some(lk) => lk.card.power,
            None => self.power(id),
        }
    }

    /// Toughness, as `last_known_power`.
    pub fn last_known_toughness(&self, id: ObjectId) -> Option<i32> {
        match self.last_known_info(id) {
            Some(lk) if lk.is_on_battlefield() && !lk.card.is_creature() => None,
            Some(lk) => lk.card.toughness,
            None => self.toughness(id),
        }
    }

    /// Base power (rule 208.4b), as `last_known_power`.
    pub fn last_known_base_power(&self, id: ObjectId) -> Option<i32> {
        match self.last_known_info(id) {
            Some(lk) if !lk.card.is_creature() => None,
            Some(lk) => lk.base_power_as_it_left.or(lk.card.power),
            None => self.base_power(id),
        }
    }

    /// Base toughness (rule 208.4b), as `last_known_power`.
    pub fn last_known_base_toughness(&self, id: ObjectId) -> Option<i32> {
        match self.last_known_info(id) {
            Some(lk) if !lk.card.is_creature() => None,
            Some(lk) => lk.base_toughness_as_it_left.or(lk.card.toughness),
            None => self.base_toughness(id),
        }
    }

    /// Rules 113.7a / 608.2h: the last known information of an object that
    /// left the battlefield (or the stack), unless it is on the battlefield
    /// now (its current information).
    fn last_known_info(&self, id: ObjectId) -> Option<&GameObject> {
        if self.object(id).is_some_and(|o| o.is_on_battlefield()) {
            return None;
        }
        self.last_known.get(&id).map(|o| &**o)
    }

    /// Rules 400.7 / 608.2h: a card chosen in a graveyard is that card, not
    /// the permanent it was before it died: its information is its current
    /// one while it's there, and as it last existed there once it has left.
    /// `None` for an object that isn't, and didn't last leave, a graveyard.
    pub fn as_graveyard_card(&self, id: ObjectId) -> Option<&GameObject> {
        match self.object(id) {
            Some(o) => matches!(o.zone, Zone::Graveyard(_)).then_some(o),
            None => self
                .last_known_off_battlefield(id)
                .or_else(|| self.last_known.get(&id).map(|o| &**o))
                .filter(|o| matches!(o.zone, Zone::Graveyard(_))),
        }
    }

    /// The card `id` is, as it is anywhere but the battlefield and the
    /// stack: its own characteristics, front face up and unflipped,
    /// whatever the permanent or spell it is now copies, transformed into
    /// or was cast as (rules 400.7, 707.2, 710.2, 712.8a). One that has
    /// moved on since is still that card (608.2h). `None` for a token or a
    /// copy of a spell, which aren't cards (108.2b).
    pub(crate) fn card_it_is(
        &self,
        id: ObjectId,
    ) -> Option<std::sync::Arc<crate::card::CardDefinition>> {
        let o = self
            .object(id)
            .or_else(|| self.last_known_off_battlefield(id))
            .or_else(|| self.last_known.get(&id).map(|o| &**o))?;
        // Rule 608.2h: last known information keeps the characteristics it
        // had in `card`, and apart from them the card itself.
        let card = o
            .original_card
            .as_ref()
            .or(o.copiable_as_it_left.as_ref())
            .unwrap_or(&o.card);
        if card.is_token || o.is_copy {
            return None;
        }
        Some(crate::mechanics::flip::half(
            crate::mechanics::double_faced::front_face(card.clone()),
            false,
        ))
    }

    /// Rules 608.2h / 400.7: a card that is gone from the graveyard, exile
    /// or command zone it had this id in, after dying (or leaving the
    /// battlefield) earlier this turn: as it last existed in that zone.
    /// `last_known_object` gives the permanent it was instead, for that
    /// permanent's "this" abilities (603.10a).
    pub fn last_known_off_battlefield(&self, id: ObjectId) -> Option<&GameObject> {
        if self.object(id).is_some() {
            return None;
        }
        self.last_known_off_battlefield.get(&id).map(|o| &**o)
    }

    /// Where "this card" is now: the object itself, or the object it became
    /// after one zone change (rule 400.7), for abilities that refer to the
    /// card after it left the battlefield ("return this card to its owner's
    /// hand"). Rule 400.7e: an ability that triggered on the object moving
    /// finds the new object this way. Rules 603.6e / 400.7f: an Aura's "when
    /// enchanted creature dies" ability finds the Aura card in its owner's
    /// graveyard this way, after state-based actions put it there.
    pub fn current_id(&self, id: ObjectId) -> Option<ObjectId> {
        if self.objects.contains_key(&id) {
            return Some(id);
        }
        self.objects
            .values()
            .find(|o| o.came_from(id))
            .map(|o| o.id)
    }

    /// Rule 603.7c: whether a delayed triggered ability yet to trigger (or
    /// that will again) is about this object.
    pub(crate) fn delayed_trigger_refers_to(&self, id: ObjectId) -> bool {
        let object = crate::target::Target::Object(id);
        self.delayed_triggers
            .iter()
            .any(|d| d.targets.contains(&object) || d.outer_roles.names(&object))
    }

    /// Whether `id` is a spell on the stack, not one resolving.
    pub(crate) fn is_spell_on_stack(&self, id: ObjectId) -> bool {
        self.stack
            .iter()
            .any(|e| e.source == crate::stack::StackSource::Spell(id))
    }

    /// Removes the spell `id`'s entry from the stack as the spell leaves it
    /// other than by resolving (countered, exiled, returned), keeping it in
    /// `left_stack` (rules 608.2h / 707.10). `None` if it isn't a spell on
    /// the stack.
    pub(crate) fn take_spell_entry(&mut self, id: ObjectId) -> Option<crate::stack::StackEntry> {
        let pos = self
            .stack
            .iter()
            .position(|e| matches!(e.source, crate::stack::StackSource::Spell(x) if x == id))?;
        let entry = self.stack.remove(pos);
        self.left_stack.push(entry.clone());
        Some(entry)
    }

    /// The object as it is now, or as it last existed on the battlefield if
    /// it left this turn (rules 113.7a, 608.2h).
    pub fn last_known_object(&self, id: ObjectId) -> Option<&GameObject> {
        self.object(id)
            .filter(|o| o.is_on_battlefield())
            .or_else(|| self.last_known.get(&id).map(|o| &**o))
            .or_else(|| self.object(id))
    }

    /// Adds an entry to the game log (messages in `i18n/en/log.ftl`).
    pub(crate) fn log(&mut self, message: crate::i18n::Message) {
        self.log.push(message);
    }

    /// A stack entry as the log names it: the spell's name ("a face-down
    /// spell" for one with none, rule 708.2), or "ability of [source]".
    pub(crate) fn entry_name(&self, entry: &crate::stack::StackEntry) -> crate::i18n::Arg {
        match &entry.source {
            crate::stack::StackSource::Spell(id) => self.name_arg(*id),
            crate::stack::StackSource::Ability { source_name, .. } => crate::i18n::msg!(
                "log-ability-of",
                source = crate::mechanics::face_down::name_arg(source_name)
            )
            .into(),
        }
    }

    /// The object's name as the log shows it (`name_of`): a card's
    /// name, a face-down object's words (rule 708.2), or its id when it's unknown. A card in a hidden zone is
    /// named only to the players who know it (400.2; `Arg::HiddenName`).
    pub(crate) fn name_arg(&self, id: ObjectId) -> crate::i18n::Arg {
        if let Some(o) = self.object(id) {
            let hidden = matches!(
                o.zone,
                crate::zone::Zone::Hand(_) | crate::zone::Zone::Library(_)
            );
            return if hidden && !o.face_down && !o.card.is_token {
                let knowers = crate::visibility::knowers(self, id);
                crate::visibility::name_known_to(self, o.name_arg(), knowers, Some(id))
            } else {
                o.name_arg()
            };
        }
        self.last_known
            .get(&id)
            .map(|o| o.name_arg())
            .or_else(|| {
                // Rule 113.1c: an ability on the stack, or one that was.
                let ability = self.ability_known(id)?;
                Some(self.entry_name(ability))
            })
            .unwrap_or_else(|| crate::i18n::Arg::Text(format!("{id}")))
    }

    /// A player's name, as the log shows it (data, shown as it is).
    pub(crate) fn player_arg(&self, p: PlayerId) -> crate::i18n::Arg {
        crate::engine::log::player(self, p)
    }

    /// The spell or ability whose instructions `ctx` follows, as the origin
    /// of what it creates: the one resolving, or an effect followed in the
    /// middle of that, or of no resolution at all (rule 614.1a: "exile it
    /// instead. When you do, ...").
    pub(crate) fn origin_in(&self, ctx: &ResolutionContext) -> EffectOrigin {
        let resolving = self.resolving.as_ref();
        if let Some(by) = &ctx.created_by {
            return by.origin.clone();
        }
        resolving
            .filter(|r| r.source == ctx.source)
            .and_then(|_| self.resolving_origin())
            .unwrap_or_else(|| self.origin_of(ctx.source, ctx.text.clone()))
    }

    /// The spell or ability resolving now, as the origin of what it
    /// creates (`EffectOrigin`); `None` outside a resolution.
    pub(crate) fn resolving_origin(&self) -> Option<EffectOrigin> {
        let r = self.resolving.as_ref()?;
        // What a delayed or reflexive ability creates is in the words of
        // what created it.
        if let Some(by) = &r.created_by {
            return Some(by.origin.clone());
        }
        Some(self.origin_of(r.source, r.text.clone()))
    }

    /// The object `id`, as it is or last existed, as the origin of what an
    /// ability of it with this text creates (`None`: the card itself does).
    pub(crate) fn origin_of(&self, id: ObjectId, text: Option<String>) -> EffectOrigin {
        let o = self
            .object(id)
            .or_else(|| self.last_known.get(&id).map(|o| &**o));
        EffectOrigin {
            source: id,
            name: o.map_or_else(|| self.name_of(id), |o| o.display_name().to_string()),
            oracle_id: o.and_then(|o| o.card.oracle_id.clone()),
            text,
        }
    }

    /// The object's name, or (rule 113.7a) its name as it last existed if
    /// it's gone ("sacrifice it. When you do, ...": the reflexive ability's
    /// source).
    pub(crate) fn name_of(&self, id: ObjectId) -> String {
        self.object(id)
            .or_else(|| self.last_known.get(&id).map(|o| &**o))
            .map(|o| o.display_name().to_string())
            .unwrap_or_else(|| format!("{id}"))
    }
}

/// An object's abilities as its current characteristics list them
/// (`GameState::ability_list`): shared with the layer system's memo, read
/// as a slice.
#[derive(Clone, Debug, Default)]
pub struct AbilityList(Option<Arc<CardDefinition>>);

impl AbilityList {
    /// The abilities `card` lists.
    pub fn of(card: Arc<CardDefinition>) -> AbilityList {
        AbilityList(Some(card))
    }
}

impl std::ops::Deref for AbilityList {
    type Target = [Ability];
    fn deref(&self) -> &[Ability] {
        match &self.0 {
            Some(c) => &c.abilities[..],
            None => &[],
        }
    }
}

/// The abilities an object has as a player casts it
/// (`GameState::abilities_as_cast`), read as a slice.
#[derive(Clone, Debug)]
pub enum AbilitiesAsCast {
    /// Its own.
    Own(AbilityList),
    /// Those and the ones it's given.
    With(Vec<Ability>),
}

impl std::ops::Deref for AbilitiesAsCast {
    type Target = [Ability];
    fn deref(&self) -> &[Ability] {
        match self {
            AbilitiesAsCast::Own(list) => list,
            AbilitiesAsCast::With(all) => all,
        }
    }
}

impl<'a> IntoIterator for &'a AbilitiesAsCast {
    type Item = &'a Ability;
    type IntoIter = std::slice::Iter<'a, Ability>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a AbilityList {
    type Item = &'a Ability;
    type IntoIter = std::slice::Iter<'a, Ability>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The types `ManaProduce::ChoiceOrChosenColor` offers: those it names and
/// the color its source's player chose, each once.
pub(crate) fn or_chosen_color(
    options: &[ManaType],
    chosen: Option<crate::mana::Color>,
) -> Vec<ManaType> {
    let mut out = options.to_vec();
    if let Some(color) = chosen.map(ManaType::from_color)
        && !out.contains(&color)
    {
        out.push(color);
    }
    out
}
