//! What a player is asked, and what the answer is for.

use super::{ChosenFor, GameState, is_one_play, is_yes, is_zero_u32, one_play, yes};
use crate::effect::{CardDestination, Effect, RestDestination};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::target::{Target, TargetSpec};
use serde::{Deserialize, Serialize};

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
