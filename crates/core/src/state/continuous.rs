//! Continuous effects, and the replacement and prevention effects among them (rules 611, 614, 615).

use super::{GameState, TriggersWhen};
use crate::ability::Ability;
use crate::effect::Effect;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaType;
use crate::target::Target;
use serde::{Deserialize, Serialize};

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
