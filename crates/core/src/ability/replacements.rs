//! Replacement and prevention effects (rules 614, 615): the event replaced, and what happens instead.

use super::{Ability, Keyword, KeywordAbility, Who, is_zero_u32};
use crate::effect::{Amount, Condition, Effect};
use crate::mana::ManaType;
use crate::object::CounterKind;
use crate::target::ObjectFilter;
use serde::{Deserialize, Serialize};

/// How much of each damage event a static prevention effect prevents.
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
pub enum PreventionAmount {
    /// "Prevent that damage" (rule 615.1a).
    #[default]
    All,
    /// "Prevent N of that damage" (rule 615.10: N of each damage event),
    /// N computed for this ability's controller with its source as "this"
    /// as the damage would be dealt ("X, where X is the number of
    /// creatures you control").
    N(Amount),
    /// "If [a source] would deal N or less damage to [it], prevent that
    /// damage" (rule 615.1a): all of a damage event of at most N, none of a
    /// greater one; N computed as for `N`.
    AllIfAtMost(Amount),
    /// "Prevent all but N of that damage".
    AllBut(u32),
    /// "Prevent half that damage, rounded up" (rules 615.1a, 107.1a: half
    /// of each damage event, rounded up).
    HalfRoundedUp,
    /// "For each 1 damage that would be dealt to [it], if it has a [kind]
    /// counter on it, remove a [kind] counter from it and prevent that 1
    /// damage" (rule 615.1a): as much as the damaged permanent has such
    /// counters, removing one for each 1 prevented (none when the damage
    /// can't be prevented, 615.12).
    OnePerCounter(CounterKind),
    /// "If [a source] would deal damage to you and/or one or more
    /// [permanents you control], prevent N of that damage" (rules 615.10,
    /// 615.7): N of all the damage each source would deal at the same time
    /// to the players and permanents the ability protects together, not N
    /// of each recipient's; when that source's damage to two or more of
    /// them is more than N, the ability's controller divides the N among
    /// them before the damage is dealt
    /// (`Decision::PreventionDivisionChoice`), else it goes to the damage
    /// in the order it's dealt. N is computed as for `N`.
    NPerSource(Amount),
    /// "You may prevent [amount] of that damage" (rules 615.1, 616.1): the
    /// ability's controller chooses, as each damage event it applies to
    /// would be dealt, whether it applies to it
    /// (`Decision::OptionalPreventionChoice`): for each source and each
    /// player or permanent separately (Battletide Alchemist's ruling).
    Optional(Box<PreventionAmount>),
}

impl PreventionAmount {
    pub fn is_all(&self) -> bool {
        *self == PreventionAmount::All
    }

    /// "You may prevent ...": this amount, which the ability's controller
    /// chooses whether to apply to each damage event.
    pub fn optional(self) -> PreventionAmount {
        PreventionAmount::Optional(Box::new(self))
    }

    /// Whether it's optional ("you may prevent"), and the amount it
    /// prevents when it applies.
    pub fn unwrapped(&self) -> (bool, &PreventionAmount) {
        match self {
            PreventionAmount::Optional(inner) => (true, inner.unwrapped().1),
            other => (false, other),
        }
    }
}

/// What a damage trigger looks for the damage to be dealt to.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum DamageRecipient {
    /// A player (whose relation to the controller is `Who`).
    Player(Who),
    /// Anything (a player, creature, planeswalker or battle).
    Anything,
    /// A creature: the creature dealt damage is the extra object (not the
    /// source).
    Creature,
}

/// Modifications a copy effect makes as part of the copying process (rule
/// 707.9b): "except its name is ..., it's a 4/4, and it's a [type] in
/// addition to its other types". The final values are copiable values.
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
pub struct CopyExceptions {
    /// "A copy of [that card]", of a card that may have become a permanent
    /// or a spell since (rules 707.2, 400.7, 712.8a): what's copied is the
    /// card it is, front face up (`GameState::card_it_is`), not what that
    /// permanent or spell is a copy of, transformed into or cast as. For
    /// `Effect::BecomeCopy`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub of_card: bool,
    pub name: Option<String>,
    /// Base power and toughness; rule 707.9d: a characteristic-defining
    /// ability of the original that defines them isn't copied.
    pub power_toughness: Option<(i32, i32)>,
    /// Rules 707.9b / 608.2h: "except its power is equal to [amount] and its
    /// toughness is equal to [amount]": `power_toughness` computed once, as
    /// the copy effect applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power_toughness_amounts: Option<Box<(crate::effect::Amount, crate::effect::Amount)>>,
    /// Rule 707.9b: "its power and toughness are equal to this creature's
    /// power and toughness": the copy's base power and toughness are its
    /// own copiable values' (719.3b: a prototyped one's are the
    /// prototype's), not the copied object's; 707.9d: a P/T-defining
    /// ability of the original isn't copied.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own_power_toughness: bool,
    /// Card types "in addition to its other types".
    pub add_types: Vec<crate::card::CardType>,
    /// Subtypes "in addition to its other types".
    pub add_subtypes: Vec<String>,
    /// "Except it's a [Human Mercenary Villain creature]" (not "in addition
    /// to its other types", rule 205.1a): these card types replace the
    /// copied ones, and the subtypes that belong to none of the new types
    /// go with the old ones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_types: Option<Vec<crate::card::CardType>>,
    /// And these subtypes replace the copied ones (rule 205.1a).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_subtypes: Option<Vec<String>>,
    /// "Except it's legendary" (rules 707.9b, 205.4b: the copy gains the
    /// supertype and keeps the others).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add_supertypes: Vec<crate::card::Supertype>,
    /// "And it isn't legendary" (707.9b: a modification of the copiable
    /// values).
    #[serde(default)]
    pub not_legendary: bool,
    /// Rules 707.9e-f: "it enters with an additional [counter] on it if
    /// it's a [card type]" / "if you control that creature": an additional
    /// effect that applies only if its condition holds.
    #[serde(default, deserialize_with = "copy_counters_or_by_type")]
    pub counters_if: Vec<(CopyCountersIf, CounterKind, u32)>,
    /// Rule 707.9c: "except it doesn't copy that creature's color".
    #[serde(default)]
    pub keep_color: bool,
    /// Rule 707.9b: "except that the copy is red": these colors replace the
    /// copied ones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set_colors: Option<Vec<crate::mana::Color>>,
    /// Rules 707.9b / 105.3: "it's red in addition to its other colors":
    /// these colors join the copied ones.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add_colors: Vec<crate::mana::Color>,
    /// Rule 707.9a: "and it has [ability]".
    #[serde(default)]
    pub add_abilities: Vec<Ability>,
    /// Rule 707.9b: "except it doesn't have [keyword]" / "except for its
    /// epic ability" (702.50a): these keywords aren't copied.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub without_keywords: Vec<Keyword>,
    /// Rule 707.9b: "except it loses [keyword ability]" ("and loses
    /// soulbond"): no ability that is an instance of these is copied, both
    /// halves of soulbond included (702.95a).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub without_keyword_abilities: Vec<KeywordAbility>,
    /// Rules 707.9a / 707.9f: "and, if it's a creature, it ... has
    /// changeling": abilities it gains only if its condition on the copy
    /// holds (`CopyCountersIf::CopyIs` / `Always`; judged with the copy's
    /// other exceptions applied).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add_abilities_if: Vec<(CopyCountersIf, Ability)>,
    /// Rule 707.9b: "it has no mana cost" (embalm 702.128a, eternalize):
    /// the copy's mana cost is none (its mana value 0, 202.3a).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_mana_cost: bool,
    /// Rules 614.1c / 707.9e / 110.5b: "you may have this permanent enter
    /// tapped as a copy of ...": an additional effect of entering as a copy
    /// (`StaticAbility::EntersAsCopy`), so it enters tapped only if it
    /// copies something (it never becomes tapped).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub enters_tapped: bool,
    /// "If you do, it gains [haste] until end of turn" (rules 614.1c,
    /// 611.2a): the abilities it has as it enters as a copy
    /// (`StaticAbility::EntersAsCopy`) until then, which aren't among its
    /// copiable values (707.2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub until_end_of_turn: Vec<Ability>,
    /// Rules 611.2b / 708.8: "until this creature is turned face down, it
    /// becomes a copy of ...": the copy effect ends as the permanent is
    /// turned face down (`GameObject::copy_until_turned_face_down`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub until_turned_face_down: bool,
    /// Rules 707.9b / 306.5b: "has starting loyalty N": the copy's printed
    /// loyalty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starting_loyalty: Option<u32>,
    /// Rules 707.9e / 122.6a: "the token enters with [N] [kind] counters on
    /// it", N computed as the token is created (608.2h: "half that many,
    /// rounded down"), or "[this permanent] enters [as a copy] with X
    /// additional [kind] counters" (`StaticAbility::EntersAsCopy`, N
    /// computed as it enters, X the spell's, 107.3m);
    /// `CopyExceptions::entering_with`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enters_with: Vec<(CounterKind, crate::effect::Amount)>,
    /// Rules 707.9e / 122.6a: "it enters with additional counters on it
    /// equal to the same number and kinds of counters the copied permanent
    /// has on it": an additional effect of the copy effect, the counters
    /// the copied object has as the copy becomes a copy (as it enters, so
    /// "enters with counters" abilities see them); `with_copied_counters`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub copied_counters: bool,
    /// Rule 707.9b: exceptions that apply only when their condition holds
    /// ("except if this creature was embalmed, the token has no mana
    /// cost, it's white, and it's a Zombie in addition", 702.128b),
    /// applied after the others; `CopyExceptions::except_if`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub except_if: Vec<(CopyCountersIf, CopyExceptions)>,
}

impl CopyExceptions {
    /// These exceptions as they apply now: the amounts in them computed
    /// (rule 608.2h) by `amount`.
    pub(crate) fn computed(&self, amount: impl Fn(&crate::effect::Amount) -> i32) -> Self {
        let mut now = self.clone();
        if let Some(pt) = now.power_toughness_amounts.take() {
            now.power_toughness = Some((amount(&pt.0), amount(&pt.1)));
        }
        now
    }
    /// "It enters with additional counters on it equal to the same number
    /// and kinds of counters the copied permanent has on it" (rules 707.9e,
    /// 122.6a).
    pub fn with_copied_counters(mut self) -> Self {
        self.copied_counters = true;
        self
    }

    /// "The token enters with [amount] [kind] counters on it" (rules
    /// 707.9e, 122.6a).
    pub fn entering_with(mut self, kind: CounterKind, amount: crate::effect::Amount) -> Self {
        self.enters_with.push((kind, amount));
        self
    }

    /// "Except if [condition], [exceptions]" (rule 707.9b): `except`
    /// applies too when `condition` holds.
    pub fn except_if(mut self, condition: CopyCountersIf, except: CopyExceptions) -> Self {
        self.except_if.push((condition, except));
        self
    }
}

/// When a copy effect's additional counters apply (rule 707.9e: an
/// additional effect of the copy effect, not a copiable value).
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
pub enum CopyCountersIf {
    /// Rule 707.9f: "if it's a [card type]": the permanent, as the copy
    /// effect without that exception would make it, has the type, by its
    /// own static abilities or another effect too (614.12).
    CopyIs(crate::card::CardType),
    /// "If you control that creature": the copied object matches the
    /// filter, judged for the copy's controller as it becomes a copy.
    Copied(ObjectFilter),
    /// No condition: "except it enters with an additional +1/+1 counter on
    /// it" (rule 707.9e).
    Always,
    /// "If this creature was embalmed" (rule 702.128b): the copy is a
    /// token a resolving embalm ability created.
    Embalmed,
}

/// `CopyExceptions::counters_if`, or its older form keyed by a card type
/// alone (in saved states): a type is `CopyCountersIf::CopyIs`.
fn copy_counters_or_by_type<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<(CopyCountersIf, CounterKind, u32)>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum ConditionOrType {
        Type(crate::card::CardType),
        Condition(CopyCountersIf),
    }
    let entries: Vec<(ConditionOrType, CounterKind, u32)> = Vec::deserialize(d)?;
    Ok(entries
        .into_iter()
        .map(|(c, counter, n)| {
            let c = match c {
                ConditionOrType::Type(t) => CopyCountersIf::CopyIs(t),
                ConditionOrType::Condition(c) => c,
            };
            (c, counter, n)
        })
        .collect())
}

/// Something about to happen, as the abilities that would stop or change it
/// name it: one a `StaticAbility::Cant` forbids (rules 101.2, 614.17), or
/// one a `StaticAbility::Replace` modifies (614.1).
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
pub enum ProposedEvent {
    /// "If [filter] would be put into a graveyard from anywhere".
    PutIntoGraveyard { what: ObjectFilter },
    /// "If [who] would mill one or more cards" (rule 701.17a).
    Mill { who: Who },
    /// "If [filter] would leave the battlefield" (rule 614.1a), for "exile
    /// it instead of putting it anywhere else".
    LeavesBattlefield { what: ObjectFilter },
    /// "If [who] would search a library" (rule 701.23f).
    SearchLibrary {
        who: Who,
        /// Only their own library, for a spell or ability they control:
        /// "[spells and abilities] can't cause their controller to search
        /// their library".
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        own_effect: bool,
    },
    /// "If [a spell or ability an opponent controls causes you to] discard
    /// [filter]".
    Discarded {
        what: ObjectFilter,
        by_opponent: bool,
    },
    /// "If an effect would create one or more [filter] tokens under [a
    /// player's] control" (the filter is matched against the tokens'
    /// characteristics as the effect would create them, rule 111.4). "If
    /// you would create one or more tokens": any player's control, of
    /// tokens you own, as the player creating a token is its owner (111.2).
    TokensCreated {
        by: Who,
        #[serde(default)]
        what: Option<ObjectFilter>,
    },
    /// "If one or more [kind] counters would be put on [filter]" (any kind
    /// when `counter` is `None`), whatever puts them.
    CountersPut {
        on: ObjectFilter,
        #[serde(default)]
        counter: Option<CounterKind>,
        /// Whose putting them it applies to (rule 122.6: a player puts
        /// counters; 122.6a: counters an object enters with are put by its
        /// controller unless the effect says otherwise): "if you would put
        /// one or more counters" is `You`, "if one or more counters would
        /// be put" `Any`.
        #[serde(default = "Who::any", skip_serializing_if = "Who::is_any")]
        by: Who,
        /// "... on a permanent or player" (rules 122.1 / 122.6: counters
        /// put on a player, such as poison counters, 122.1f): it also
        /// applies to counters put on these players; `None`: on permanents
        /// only.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        on_players: Option<Who>,
        /// "If an effect would put" them (rule 614.16): not those put on to
        /// pay a cost (118.1, 606.4), by a turn-based action (a Saga's lore
        /// counter, 715.3c) or as a result of combat damage (120.3d).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        by_effect: bool,
    },
    /// "[Kind] counters [would be] removed from [filter]" (rule 122.1; any
    /// kind when `counter` is `None`), by a cost, an effect or the rules. It
    /// can be forbidden (`StaticAbility::cant_lose_counters`), not yet
    /// replaced.
    CountersRemoved {
        from: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        counter: Option<CounterKind>,
    },
    /// "If [a player] would gain life" (rules 614.1a, 119.3). Written with
    /// `ProposedEvent::life_gained(who)`.
    LifeGained {
        who: Who,
        /// "If a spell or ability would cause its controller to gain life"
        /// (rule 119.3): only life gained as an effect of a spell or ability
        /// controlled by the player who would gain it — not from lifelink
        /// damage, whose source causes the gain (120.3f, 702.15b).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        own_spell_or_ability: bool,
    },
    /// "If [a player] would lose life" (rules 614.1a, 119.3): life lost to
    /// an effect, from damage (120.3a: the damage itself is unchanged) or
    /// paid (119.4: paying life is losing it).
    LifeLost {
        who: Who,
        /// Only the life damage causes a player to lose (120.3a): "damage
        /// doesn't cause you to lose life". The damage is still dealt, and
        /// life is still lost and paid otherwise.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        from_damage: bool,
    },
    /// "If [a player] would lose life from radiation" (rules 729.1a,
    /// 614.1a): the inherent ability of their rad counters; replaced by an
    /// `Instead::Effect`, "that many" being the life.
    LifeLostFromRadiation { who: Who },
    /// "If [a player's] life total would be reduced to 0 or less" (rules
    /// 614.1a, 119.3, 119.4, 120.3a): life lost to an effect, from damage
    /// or paid that would leave that player's life total at 0 or less,
    /// after the effects modifying how much; replaced by an
    /// `Instead::Effect`, none of it is lost (the damage itself is still
    /// dealt). The effect happens for the replacement's controller, "that
    /// player" being the player and "that many" the life.
    LifeReducedToZeroOrLess { who: Who },
    /// "If [a player] would pay life [while condition]" (rules 119.4,
    /// 614.1a): the whole payment is the event; replaced by an
    /// `Instead::Effect`, no life is paid (or lost). Whether the life can be
    /// paid is still judged by the life total (119.4). `condition` is judged
    /// for the replacement's controller with `Amount::EventAmount` the life
    /// to be paid ("while your library has at least that many cards in
    /// it"); unmet, the payment happens as usual.
    LifePaid {
        who: Who,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        condition: Option<crate::effect::Condition>,
    },
    /// "If [who] would lose the game" (rules 614.1a, 104.3): every way a
    /// player loses (0 or less life, a draw from an empty library, ten
    /// poison counters, 704.5a-c; an effect saying they lose, 104.3e), but
    /// not an opponent's "you win the game" (104.2b) nor a concession
    /// (104.3a); replaced by an `Instead::Effect`, the player stays in the
    /// game and the effect happens for the replacement's controller.
    LoseGame { who: Who },
    /// "[Who] can't become the monarch" (rule 726.1).
    BecomesMonarch { who: Who },
    /// "[Who] can't win the game": an effect stating that they win (rule
    /// 104.2b).
    WinGame { who: Who },
    /// "If [filter] is tapped for [N or more] mana" (rule 106.12b: "tapped
    /// for mana of a specific ... amount"): modifies the mana that ability
    /// produces. Written with `ProposedEvent::tapped_for_mana(..)` and
    /// `.producing_at_least(n)`.
    TappedForMana {
        what: ObjectFilter,
        /// It applies only when the ability would produce at least this
        /// much mana (0: any).
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        at_least: u32,
        /// "... instead of any other color": only the colored mana it would
        /// produce is replaced, colorless mana staying as it is.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        colored_only: bool,
    },
    /// "If a spell or ability [a player controls] would add colored mana"
    /// (rules 106.3, 614.1a): each colored mana it would add, colorless mana
    /// staying as it is; with `Instead::ProducesType` ("that much white
    /// mana").
    ColoredManaAdded { by: Who },
    /// "If [a player] would draw [N] or more cards" (rule 121.2a: applied to
    /// the whole instruction, before any single draw).
    DrawsSeveral { who: Who, at_least: u32 },
    /// "If [filter source] would deal [combat / noncombat] damage [to an
    /// opponent or a permanent an opponent controls]" (rules 120.2a-b:
    /// combat damage and damage dealt as an effect of a spell or ability).
    DamageDealt {
        source: ObjectFilter,
        opponents_only: bool,
        #[serde(default)]
        combat: Option<bool>,
        /// "If damage would be dealt to [filter permanent]" (rule 614.1a):
        /// only damage dealt to a permanent matching it (or, with
        /// `to_player`, to a matching player).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<ObjectFilter>,
        /// "... to [a player / an opponent]" (rules 614.1a, 120.3): damage
        /// dealt to a player matching it. With `to` and `to_player` both
        /// `None` the damage may be dealt to anything; with either set, it
        /// must be dealt to what one of them names ("to a creature, battle,
        /// or opponent").
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to_player: Option<Who>,
    },
    /// "If [a player] would draw a card [while condition]" (rules 121.6,
    /// 614.11), the condition evaluated for the ability's controller
    /// ("while your library has no cards in it").
    Draw {
        who: Who,
        condition: Option<Condition>,
        /// Only a draw after this many this turn: "can't draw more than one
        /// card each turn" (121.2b).
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        already_drawn: u32,
    },
    /// "If [who] would learn" (rules 701.48a, 614.1a), with
    /// `Instead::Effect` or `Instead::Optional(Instead::Effect)` ("you may
    /// instead return this card to the battlefield"): the learning
    /// doesn't happen, the effect does.
    Learn { who: Who },
    /// "If [filter] would connive" (rule 701.50).
    Connive { what: ObjectFilter },
    /// "If [filter] would explore" (rules 701.44a, 614.1a), with
    /// `Instead::EffectThenEvent`: "instead you [effect], then that
    /// creature explores".
    Explore { what: ObjectFilter },
    /// "If [who] would proliferate" (rules 701.34a, 614.1a), with
    /// `Instead::Double`: "proliferate twice instead" (each a whole
    /// proliferate, with its own choice and event).
    Proliferate { who: Who },
    /// "If [who] would copy a spell one or more times" (rules 614.1a,
    /// 707.10), with `Instead::Plus`: "instead copy it that many times plus
    /// an additional time. You may choose new targets for the additional
    /// copy" (even when nothing lets that player choose new targets for the
    /// others). An instruction to copy several spells copies each of them.
    /// Not for copying a card or an ability.
    SpellCopied { by: Who },
    /// "If [who] would scry a number of cards" (rule 701.22a; scry 0 is no
    /// event, 701.22b), for "scry that many cards plus one instead" or, with
    /// `Instead::Effect`, "draw that many cards instead" (that many is
    /// `Amount::EventAmount`, however many cards the library has); it isn't
    /// a scry then, so nothing that triggers on one does.
    Scry { who: Who },
    /// "If [who] would face a villainous choice" (rules 701.55c, 614.1a),
    /// with `Instead::Plus`: "they face that choice an additional time".
    VillainousChoice { who: Who },
    /// "If [a player] would lose unspent mana" (rule 106.4: as steps and
    /// phases end).
    LoseUnspentMana { who: Who },
    /// "If [filter] would enter [the battlefield]" (rules 614.1a, 614.12),
    /// with `Instead::Exile`: "exile it instead". Which permanents it
    /// applies to is judged as each would exist on the battlefield (614.12:
    /// under the control it would enter with, face down if it would enter
    /// face down, a token if it's a copy of a permanent spell, 111.13);
    /// `Predicate::WasCast` tells a resolving permanent spell from a card
    /// put onto the battlefield ("and it wasn't cast"). Created tokens are
    /// entering too (111.1).
    Enters { what: ObjectFilter },
    /// "If [filter] would be destroyed" (rules 614.1a, 701.8), with
    /// `Instead::Effect`: "if enchanted land would be destroyed, instead
    /// sacrifice this Aura and that land gains indestructible until end of
    /// turn". Destruction by an effect or by the lethal damage and deathtouch
    /// state-based actions alike (701.8b); the permanent is the effect's
    /// `Objects::Triggering`.
    Destroyed { what: ObjectFilter },
    /// "If [filter] would untap during its controller's untap step" (rules
    /// 502.3, 614.1a), with `Instead::Effect`: "remove all wind counters from
    /// it instead". Only what that player would untap then: not a permanent
    /// that doesn't untap or that they choose not to untap, nor one another
    /// effect untaps, during that step or any other. The permanent is the
    /// effect's `Objects::Triggering`.
    UntapsInUntapStep { what: ObjectFilter },
    /// "If a spell or ability [`by`] control[s] would counter [a `what`
    /// spell]" (rules 614.1a, 701.6a), with `Instead::Effect`: the spell isn't
    /// countered (it stays where the effect puts it, and nothing sees it
    /// countered); the effect happens for the replacement's controller as part
    /// of the countering spell or ability's resolution (it may ask choices:
    /// "you may play that card"), the spell being `Objects::Triggering`, and
    /// that resolution then goes on. A spell that can't be countered isn't, so
    /// this doesn't apply to it (101.2).
    SpellCountered {
        by: Who,
        what: ObjectFilter,
        /// Only by a spell matching this ("can't be countered by blue or
        /// black spells").
        #[serde(default, skip_serializing_if = "Option::is_none")]
        by_spell: Option<ObjectFilter>,
    },
    /// "Abilities can't be countered" (rule 701.6a).
    AbilityCountered,
}

impl ProposedEvent {
    /// "If [who] would gain life" (rules 614.1a, 119.3).
    pub fn life_gained(who: Who) -> Self {
        ProposedEvent::LifeGained {
            who,
            own_spell_or_ability: false,
        }
    }
    /// "If [who] would lose life" (rules 614.1a, 119.3), whatever the cause.
    pub fn life_lost(who: Who) -> Self {
        ProposedEvent::LifeLost {
            who,
            from_damage: false,
        }
    }
    /// "If a spell or ability would cause its controller to gain life"
    /// (rule 119.3), on `LifeGained`.
    pub fn caused_by_own_spell_or_ability(self) -> Self {
        match self {
            ProposedEvent::LifeGained { who, .. } => ProposedEvent::LifeGained {
                who,
                own_spell_or_ability: true,
            },
            other => panic!("caused_by_own_spell_or_ability on {other:?}"),
        }
    }
    /// "If [filter] is tapped for mana" (rule 106.12b).
    pub fn tapped_for_mana(what: ObjectFilter) -> Self {
        ProposedEvent::TappedForMana {
            what,
            at_least: 0,
            colored_only: false,
        }
    }
    /// "... for N or more mana" (rule 106.12b), on `TappedForMana`.
    pub fn producing_at_least(self, n: u32) -> Self {
        match self {
            ProposedEvent::TappedForMana {
                what, colored_only, ..
            } => ProposedEvent::TappedForMana {
                what,
                at_least: n,
                colored_only,
            },
            other => panic!("producing_at_least on {other:?}"),
        }
    }
    /// "... mana of [a color] instead of any other color" (rule 106.12b), on
    /// `TappedForMana`: colorless mana isn't replaced.
    pub fn colored_mana_only(self) -> Self {
        match self {
            ProposedEvent::TappedForMana { what, at_least, .. } => ProposedEvent::TappedForMana {
                what,
                at_least,
                colored_only: true,
            },
            other => panic!("colored_mana_only on {other:?}"),
        }
    }
    /// "If [source] would deal damage [to (permanents matching `to`) or
    /// (players matching `to_player`)]" (rule 614.1a; to anything when both
    /// are `None`): "if a noncreature source you control would deal damage
    /// to a creature, battle, or opponent".
    pub fn damage_dealt(
        source: ObjectFilter,
        to: Option<ObjectFilter>,
        to_player: Option<Who>,
    ) -> Self {
        ProposedEvent::DamageDealt {
            source,
            opponents_only: false,
            combat: None,
            to,
            to_player,
        }
    }

    /// "All [combat] damage that would be dealt to [a player] [by `from`
    /// sources]" ("all damage that would be dealt to you by unblocked
    /// creatures"); `None`: by anything, and of either kind.
    pub fn damage_to_player(who: Who, from: Option<ObjectFilter>, combat: Option<bool>) -> Self {
        ProposedEvent::DamageDealt {
            source: from.unwrap_or_else(|| ObjectFilter::in_zone(crate::target::FilterZone::Any)),
            opponents_only: false,
            combat,
            to: None,
            to_player: Some(who),
        }
    }

    /// "If [by] would put one or more [counter] counters on [on]" (rules
    /// 614.1a, 122.6; any kind when `counter` is `None`).
    pub fn counters_put(on: ObjectFilter, counter: Option<CounterKind>, by: Who) -> Self {
        ProposedEvent::CountersPut {
            on,
            counter,
            by,
            on_players: None,
            by_effect: false,
        }
    }

    /// "If an effect would put one or more [counter] counters on [on]" (rule
    /// 614.16): a `CountersPut` of an effect's counters only. Other events
    /// are unchanged.
    pub fn by_an_effect(mut self) -> Self {
        if let ProposedEvent::CountersPut { by_effect, .. } = &mut self {
            *by_effect = true;
        }
        self
    }

    /// "If [by] would put one or more [counter] counters on [on]" with `on`
    /// a player and no permanent ("if you would get one or more poison
    /// counters", rules 614.1a, 122.6).
    pub fn counters_put_on_players(counter: Option<CounterKind>, by: Who, on: Who) -> Self {
        ProposedEvent::CountersPut {
            // No object: an empty "any of".
            on: ObjectFilter::permanent().with(crate::target::Predicate::AnyOf(vec![])),
            counter,
            by,
            on_players: Some(on),
            by_effect: false,
        }
    }

    /// "... on a permanent or player": a `CountersPut` that also applies
    /// to counters put on these players (rule 122.6). Other events are
    /// unchanged.
    pub fn or_players(mut self, who: Who) -> Self {
        if let ProposedEvent::CountersPut { on_players, .. } = &mut self {
            *on_players = Some(who);
        }
        self
    }
}

/// What happens instead (rule 614.1a).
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
pub enum Instead {
    /// "It enters under your control instead" (of `ProposedEvent::Enters`),
    /// "it's created under your control instead" (of
    /// `ProposedEvent::TokensCreated`); rule 616.1b: applied before the
    /// other effects that would modify the event. A token is still owned by
    /// the player creating it (111.2).
    EntersUnderYourControl,
    Exile,
    ShuffleIntoLibrary,
    /// "Put it on top of its owner's library instead" (rule 614.1a), for
    /// `ProposedEvent::PutIntoGraveyard` ("if this creature would die").
    PutOnTopOfLibrary,
    /// "Put it on the bottom of its owner's library instead" (rule 614.1a),
    /// for `ProposedEvent::PutIntoGraveyard` ("if that spell would be
    /// put into a graveyard").
    PutOnBottomOfLibrary,
    /// "Return it to its owner's hand instead" (rule 614.1a), for
    /// `ProposedEvent::PutIntoGraveyard` ("if a creature you control
    /// would die"): judged by the object where it is (a creature dying is
    /// one on the battlefield).
    ReturnToHand,
    PutOntoBattlefield,
    /// Twice that many / that much.
    Double,
    /// "Half that many [counters] instead, rounded down / up" (rules
    /// 614.1a, 107.1a), for `ProposedEvent::CountersPut` (each kind of
    /// counter halved on its own); "it deals half that damage, rounded
    /// down, instead", for `ProposedEvent::DamageDealt` (not prevention:
    /// unpreventable damage is halved too, and 0 damage isn't dealt).
    Half {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        round_up: bool,
    },
    /// "Triple that damage" (rule 614.1a), for
    /// `ProposedEvent::DamageDealt`; "three times that many of those
    /// tokens are created instead", for `ProposedEvent::TokensCreated`;
    /// "three times as much of that mana" (rule 106.12b), for
    /// `ProposedEvent::TappedForMana`.
    Triple,
    /// "It produces [`to`] mana instead of [`from`] mana" (rules 106.12b,
    /// 614.1a), for `ProposedEvent::TappedForMana`: only that type among the
    /// mana, as much of it.
    ProducesInsteadOf {
        from: ManaType,
        to: ManaType,
    },
    /// "It produces [this mana] instead of any other type and amount"
    /// (rules 106.12b, 614.1a), for `ProposedEvent::TappedForMana`.
    Produces(Vec<ManaType>),
    /// "It produces [type] mana instead of any other type [and amount]"
    /// (rules 106.12b, 614.1a), for `ProposedEvent::TappedForMana` and
    /// `ProposedEvent::ColoredManaAdded`: as much mana as it would have produced (`amount`: that much, when the
    /// text replaces the amount too), all of one type among `options`. With
    /// several ("mana of a color of your choice"), the player tapping it
    /// for mana names the type as they activate the ability (605.3b,
    /// `ManaSource::mana_choice`), whatever that ability offers itself.
    ProducesType {
        options: Vec<ManaType>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        amount: Option<u32>,
    },
    /// "That many [token] are created instead" (rule 614.1a, for
    /// `ProposedEvent::TokensCreated`): the tokens the effect would
    /// create are replaced by as many of these.
    CreateTokens(Box<crate::card::CardDefinition>),
    /// "Those tokens plus [a token] are created instead" (rule 614.1a, for
    /// `ProposedEvent::TokensCreated`): one of these is created along
    /// with them, in the same event (111.1); 614.5: this effect doesn't
    /// apply again to it, others do.
    AlsoCreateToken(Box<crate::card::CardDefinition>),
    /// "Those tokens plus that many [token] are created instead" (rule
    /// 614.1a, for `ProposedEvent::TokensCreated`): `AlsoCreateToken` with
    /// as many of these as there are tokens the replacement applies to.
    AlsoCreateThatMany(Box<crate::card::CardDefinition>),
    /// "Instead create one of each" (rule 614.1a, for
    /// `ProposedEvent::TokensCreated`): each token the replacement applies
    /// to ("if you would create a Clue, Food, or Treasure token") becomes
    /// one of each of these, in the same event (111.1).
    CreateOneOfEach(Vec<crate::card::CardDefinition>),
    /// "That many tokens that are copies of [the object `Objects` denotes]
    /// are created instead" (rules 614.1a, 707.2, 111.5, for
    /// `ProposedEvent::TokensCreated`): the object is evaluated for the
    /// replacement's controller with its source as "this" ("equipped
    /// creature", "enchanted permanent"); with no such object it doesn't
    /// apply.
    CreateTokenCopies(crate::effect::Objects),
    /// "[You may] instead choose [an object matching the filter] and create
    /// that many tokens that are copies of [it]" (rules 614.1a, 707.2, for
    /// `ProposedEvent::TokensCreated`, inside `Optional`): the replacement's
    /// controller chooses as they apply it (a choice, not a target; asked
    /// as `EffectChoice::ChooseObjects`); with nothing to choose it doesn't
    /// apply.
    CreateCopiesOfChosen(ObjectFilter),
    /// "You may [instead ...]" (rule 614.1a: the effect's own words make
    /// applying it optional): the replacement's controller chooses whether
    /// to apply the inner replacement as the event would happen
    /// (`EffectChoice::ApplyReplacement`). Honoured for
    /// `ProposedEvent::TokensCreated`, for `ProposedEvent::Draw` with
    /// an `Effect` inside (declined, this effect leaves the draw alone,
    /// 614.5), and for `ProposedEvent::PutIntoGraveyard` with one of the destinations
    /// that event takes inside: the affected object's controller is asked
    /// before the event, wherever it happens
    /// (`Decision::OptionalReplacement`, rule 616.1). For
    /// `ProposedEvent::DamageDealt` with one of the redirections inside, the
    /// replacement's controller is asked for each source's damage to each
    /// recipient (`Decision::OptionalRedirection`).
    Optional(Box<Instead>),
    /// "[Instead]. [Effect]" (rule 614.1a), for
    /// `ProposedEvent::PutIntoGraveyard`: what follows the object going
    /// elsewhere, the card it became being the effect's
    /// `Objects::Triggering`.
    Then(Box<Instead>, Box<Effect>),
    /// "Instead that card is revealed and [the inner replacement]" (rules
    /// 614.1a, 701.20a): the card is revealed to every player as the
    /// replacement applies, then the inner one applies. Honoured for
    /// `ProposedEvent::PutIntoGraveyard`.
    Reveal(Box<Instead>),
    /// "[Instead A] or [instead B]" (rules 614.1a, 616.1: one replacement
    /// effect offering a choice of how to replace the event): inside
    /// `Optional`, the replacement's controller chooses one of these or
    /// none in one choice (`EffectChoice::ApplyReplacement` with `options`)
    /// ("you may instead create that many [A] or that many [B]").
    /// Honoured for `ProposedEvent::TokensCreated`.
    OneOf(Vec<Instead>),
    /// "The next time [event] would happen [this turn], [instead]" (rules
    /// 614.1a, 611.2a: the effect lasts until it has applied once): on an
    /// ability a player has until end of turn (`Effect::GrantPlayerAbilities`),
    /// the inner replacement, after which those abilities end. Honoured for
    /// `ProposedEvent::Draw`, `Destroyed`, `Enters` and `LoseGame`.
    NextTimeOnly(Box<Instead>),
    /// "That much plus N" / "that many plus N" (rule 614.1a), N computed
    /// for the replacement's controller with its source as "this" as it
    /// applies (608.2h: "plus X, where X is this creature's power"). (A
    /// plain number, as states saved before it was an `Amount` have it,
    /// still reads as `Fixed`.)
    Plus(#[serde(deserialize_with = "crate::effect::amount_or_number")] Amount),
    /// "[That source] deals damage equal to N instead" when it would deal
    /// less than N (rule 614.1a), for `ProposedEvent::DamageDealt`: N
    /// computed for the replacement's controller with its source as "this"
    /// as the damage would be dealt (the comparison is made then, once);
    /// damage of N or more is left alone.
    RaiseTo(Amount),
    /// "[That source] deals N damage instead" when it would deal more than N
    /// (rule 614.1a: not prevention), for `ProposedEvent::DamageDealt`: N
    /// computed as for `RaiseTo`; damage of N or less is left alone.
    LowerTo(Amount),
    /// "[That source] deals N damage instead" whatever it would deal (rule
    /// 614.1a: not prevention; 614.5: once for each damage event, so other
    /// effects may change it afterwards), for
    /// `ProposedEvent::DamageDealt`: N computed as for `RaiseTo`.
    SetTo(Amount),
    /// "Is dealt to [the permanent matching the filter] instead" (rule
    /// 614.9: a redirection effect).
    RedirectTo(ObjectFilter),
    /// "It deals that damage to its controller instead" (rule 614.9): is
    /// dealt to the controller of the damage's source (as it is, or last
    /// existed), for the events `RedirectTo` takes.
    RedirectToSourcesController,
    /// "That damage is dealt to you instead" (rule 614.9), the replacement
    /// effect's controller, for the events `RedirectTo` takes.
    RedirectToYou,
    /// "Is dealt to its controller instead" (rule 614.9), of damage that
    /// would be dealt to a permanent: to that permanent's controller.
    RedirectToItsController,
    /// "Damage that would reduce your life total to less than N reduces it
    /// to N instead" (rules 614.1a, 120.3a), for
    /// `ProposedEvent::damage_to_player`: the damage is dealt in full (its
    /// source's lifelink and "deals damage" triggers see all of it), but the
    /// player loses life only down to N.
    ReducesLifeTotalTo(i32),
    /// "If damage dealt to [a planeswalker] would result in all loyalty
    /// counters on it being removed, instead all but N of those counters are
    /// removed" (rules 614.1a, 120.3c), for `ProposedEvent::DamageDealt`
    /// to a permanent: the damage is dealt in full (lifelink, "deals
    /// damage" triggers, excess damage), but it leaves N loyalty counters
    /// (or as many as it had, if fewer).
    RemovesAllButCounters(u32),
    /// "[Effect] instead": the event doesn't happen and this effect does,
    /// for the ability's controller with its source as "this".
    Effect(Box<Effect>),
    /// "Regenerate it" as a static ability's replacement (rule 701.19b),
    /// for `ProposedEvent::Destroyed` ("if this creature would be
    /// destroyed, regenerate it"): each time the permanent would be
    /// destroyed, instead all damage is removed from it, its controller
    /// taps it and it's removed from combat; no shield is used up. Rule
    /// 701.19c: not if it can't be regenerated.
    Regenerate,
    /// "You win the game instead" (rule 104.2b): the ability's controller.
    WinTheGame,
    /// "Instead [effect], then [the event]" (rule 614.1a: the event is
    /// replaced by the effect followed by the event itself, which this
    /// effect doesn't modify again, 614.5): "if a creature you control would
    /// connive, instead you draw a card, then that creature connives". The
    /// effect is followed for the ability's controller with its source as
    /// "this".
    EffectThenEvent(Box<Effect>),
    /// "Instead [the event], then [effect]" (rule 614.1a), for
    /// `ProposedEvent::Enters`: the permanent enters, then the effect follows
    /// for the replacement's controller as part of the same event, before
    /// anything else. Judged before it enters (614.12), with what enters at
    /// the same time not there yet either. `PlayerRef::ThatPlayer` is
    /// who put it onto the battlefield, `Objects::Triggering` the permanent.
    EventThenEffect(Box<Effect>),
    /// "That mana becomes [type] instead" (rule 614.1a, for
    /// `ProposedEvent::LoseUnspentMana`): the mana isn't lost; it stays in
    /// the pool as mana of this type.
    BecomeMana(ManaType),
    /// "Discard it, but you may put it on top of your library instead of
    /// into your graveyard" (for a discard an effect causes): the player
    /// chooses which of the discarded cards go on top (701.9c: they're then
    /// in a hidden zone without being revealed). With `reveal`, "you may
    /// reveal that card and put it on top of your library instead" (rule
    /// 701.20a): each is revealed first, so every player knows it there
    /// (logged, and remembered as known while it stays on top unshuffled).
    MayPutOnTopOfLibrary {
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        reveal: bool,
    },
    /// "Searches the top N cards of that library instead" (rule 701.23f:
    /// the search still counts as searching the library, so instructions
    /// referring to it, such as shuffling, still apply).
    SearchTopCards(u32),
    /// "Instead exile it [and then]", "with" this ability's source (rules
    /// 607.2b / 614.14: linked to the source's ability referring to cards
    /// exiled with it, which sees only cards this replacement exiled):
    /// from the zone the event's filter names ("if a creature an opponent
    /// controls would die", a permanent; "if a card ... would be put into
    /// an opponent's graveyard from anywhere", `FilterZone::Any`, rule
    /// 614.1a); `then` follows for the source's controller.
    ExileWithSource(Option<Box<Effect>>),
    /// "Exile that card with [N kind] counters on it instead" (rules
    /// 614.1a, 122.6), for `ProposedEvent::PutIntoGraveyard`.
    ExileWithCounters(Vec<(crate::object::CounterKind, u32)>),
    /// "[They] enter as copies of [the chosen creature]" (rules 614.1c,
    /// 707.5), for `ProposedEvent::Enters`, given by a resolving effect
    /// (`Effect::GrantPlayerAbilities`, usually under `NextTimeOnly`): the
    /// filter names the object (bound to it as the effect resolves, "the
    /// chosen creature"), copied as it is or as it last existed on the
    /// battlefield (707.2).
    EnterAsCopyOf(ObjectFilter),
    /// "Instead [it gets / you get] N [counters], and [effect]" (rule
    /// 614.1a), for `ProposedEvent::CountersPut`: the number of counters
    /// becomes `count` (computed for the replacement's controller with its
    /// source as "this", as it applies), and `then` follows for that
    /// controller, "that player" being the player getting them ("instead
    /// you get one poison counter and you can't get additional poison
    /// counters this turn").
    Exactly {
        count: Amount,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        then: Option<Box<Effect>>,
    },
    /// "[It] enters with N additional [kind] counters on it" (rules 614.1c,
    /// 122.6a), for `ProposedEvent::Enters`, N computed for the
    /// replacement's controller as it applies. Inside `NextTimeOnly` ("the
    /// next time one or more enchantment creatures you control enter this
    /// turn, each enters with two additional +1/+1 counters"), it applies
    /// to every permanent entering in that one event, and the abilities
    /// granted with it end once they have entered (611.2a). (A permanent's
    /// own "enters with" is `StaticAbility::EntersWithCounters`.)
    EntersWithCounters {
        counter: CounterKind,
        count: Amount,
    },
}

impl Instead {
    /// "That much plus N" with a fixed N.
    pub fn plus(n: i32) -> Instead {
        Instead::Plus(Amount::Fixed(n))
    }
    /// This replacement with its amount computed for `controller` and
    /// `source` (rule 608.2h), as it's about to apply: `Plus` then holds a
    /// fixed number (`plus_n`).
    pub(crate) fn evaluated(
        self,
        s: &crate::state::GameState,
        controller: crate::ids::PlayerId,
        source: crate::ids::ObjectId,
    ) -> Instead {
        match self {
            Instead::Plus(a) => Instead::Plus(Amount::Fixed(s.evaluate_amount(
                &a,
                controller,
                Some(source),
            ))),
            Instead::Exactly { count, then } => Instead::Exactly {
                count: Amount::Fixed(s.evaluate_amount(&count, controller, Some(source))),
                then,
            },
            other => other,
        }
    }
    /// N of an evaluated "plus N" (0 for anything else).
    pub(crate) fn plus_n(&self) -> i32 {
        match self {
            Instead::Plus(Amount::Fixed(n)) => *n,
            _ => 0,
        }
    }
}

/// What an "as this enters, choose ..." ability asks for.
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
pub enum EnterChoiceKind {
    CreatureType,
    Color,
    /// "As this enters, choose two colors" (rules 614.12a, 105.1): after
    /// `Color`, the second, a different one (`second_chosen_color`; "of the
    /// chosen colors": `SourceRelation::SecondChosenColor`). Answered as
    /// `Color` is.
    SecondColor,
    CardName,
    /// "As this enters, choose odd or even" (rule 607.2f: words with no
    /// rules meaning, linked to abilities referring to "the chosen
    /// quality"): answer `ChooseOption` 0 for even, 1 for odd.
    OddOrEven,
    /// "As this enters, choose left or right" (rule 614.12a: a direction
    /// around the table, linked to abilities referring to "the chosen
    /// direction"): answer `ChooseOption` 0 for left, 1 for right.
    Direction,
    /// "As this enters, pay any amount of life" (rule 607.2g: linked to the
    /// ability referring to "the life paid as this entered"): answer
    /// `ChooseOption` with the amount (at most your life total, 119.4).
    PayAnyLife,
    /// "... The amount you pay can't be more than [max]": as `PayAnyLife`,
    /// the most computed from the permanent's
    /// `StaticAbility::AsEntersPayLife`.
    PayLifeUpTo {
        max: u32,
    },
    /// "As this enters, it becomes your choice of ..." (rule 208.2b): answer
    /// `ChooseOption` with the index of one of the `options` of the
    /// permanent's `StaticAbility::AsEntersBecomes`.
    Becomes {
        options: u32,
    },
    /// "Choose a nonland card name" (rule 201.4a: a card name with certain
    /// characteristics must be the name of a card that has them).
    NonlandCardName,
    /// "Choose a land card name" (rule 201.4a).
    LandCardName,
    /// "Choose a creature card name" (rule 201.4a).
    CreatureCardName,
    /// "Choose an artifact card name" (rule 201.4a).
    ArtifactCardName,
    /// "Choose a nonbasic land card name" (rule 201.4a).
    NonbasicLandCardName,
    /// "Choose a card name other than a basic land card name" (rule
    /// 201.4a).
    NotBasicLandCardName,
    /// The second of "you and an opponent each choose a card name other than
    /// a basic land card name" (rules 614.12a, 201.4a): the object's
    /// `second_chosen_name`, one of "the chosen names"
    /// (`ObjectFilter::chosen_name`); with
    /// `Ability::as_enters_opponent_chooses`, the opponent's.
    SecondCardName,
    /// "Choose a nonartifact, nonland card name" (rule 201.4a).
    NonartifactNonlandCardName,
    /// "Choose a noncreature, nonland card name" (rule 201.4a).
    NoncreatureNonlandCardName,
    /// "As this enters, you may pay N life. If you don't, it enters tapped"
    /// (614.12): answer `ChooseOption` 1 to pay, 0 to decline.
    PayLifeOrEnterTapped(u32),
    /// "Choose a card type" (rule 205.2a): answer `ChooseName` with its
    /// name ("Artifact", "Enchantment", ...), one of the decision's
    /// `options`; it's the source's chosen card type
    /// (`ObjectFilter::chosen_card_type`).
    CardType,
    /// "Choose a basic land type" (rule 305.6: Plains, Island, Swamp,
    /// Mountain or Forest): answer `ChooseName`; it's the source's chosen
    /// type, as a chosen creature type is ("this land is the chosen type":
    /// `CharacteristicChanges::add_chosen_type`, `ObjectFilter::chosen_type`).
    BasicLandType,
    /// "Choose a land type" (rule 205.3i: any land type, basic or not):
    /// answer `ChooseName` with one of the decision's `options`; the
    /// source's chosen type.
    LandType,
    /// "Choose two basic land types": after `BasicLandType`, the second, a
    /// different one (`CharacteristicChanges::set_second_chosen_type`).
    SecondBasicLandType,
    /// "Choose a planeswalker type" (rule 205.3j): answer `ChooseName` with
    /// one of the decision's `options` ("Ajani", "Jace", ...); it's the
    /// source's chosen type, as a chosen creature type is
    /// (`ObjectFilter::chosen_type`).
    PlaneswalkerType,
    /// Rule 614.12c: "choose [anchor word A] or [anchor word B]": answer
    /// `ChooseOption` 0 for the first, 1 for the second (`chosen_anchor`).
    /// Likewise "choose two abilities from among [abilities]" (rule 607.2d):
    /// answer with the index of one of the combinations
    /// (`StaticAbility::AsEntersChoose::abilities`).
    AnchorWord,
    /// "As this enters, each player chooses [word A] or [word B]" (rules
    /// 614.12a, 607.2d): asked of each player in turn order, the active
    /// player first, each knowing what those before chose (101.4); answer
    /// as `AnchorWord` (`GameObject::words_chosen`; "players who chose
    /// [word]": `ControllerFilter::ChoseWord`).
    WordOfEachPlayer,
    /// "As this enters, you may behold a [quality]. If you don't, it enters
    /// tapped" (`StaticAbility::BeholdOrEntersTapped`, rule 701.4a): answer
    /// `ChooseOption` 1 to behold (you must control or hold a card of that
    /// quality; which one doesn't change the game), 0 to have it enter
    /// tapped.
    BeholdOrEnterTapped,
    /// "You may have this enter tapped. If you do, [effect]"
    /// (`StaticAbility::MayEnterTapped`): answer `ChooseOption` 1 to have it
    /// enter tapped, 0 not to.
    MayEnterTapped,
    /// Riot (rule 702.136a): answer `ChooseOption` 1 for the additional
    /// +1/+1 counter, 0 for haste.
    Riot,
    /// Tribute N (rule 702.104a), asked of the opponent: answer
    /// `ChooseOption` 1 to put N +1/+1 counters on it (paying tribute), 0
    /// not to.
    Tribute(u32),
    /// Unleash (rule 702.98a): answer `ChooseOption` 1 for the additional
    /// +1/+1 counter, 0 for none.
    Unleash,
    /// "Enters with your choice of [counters]" (rules 614.1c, 614.12;
    /// `StaticAbility::EntersWithCounterChoice`): answer `ChooseOption` with
    /// the index of a kind among those not chosen yet, in the order the
    /// ability lists them.
    Counter,
    /// "As this enters, choose a player" (rule 614.12a): asked with
    /// `Decision::ChoosePlayer`; the player is "the chosen player" of the
    /// permanent's linked abilities (607.2d; `PlayerRef::ChosenPlayer`,
    /// `ControllerFilter::ChosenPlayer`, `StaticAbility::ForChosenPlayer`).
    Player,
    /// "As this enters, choose an opponent": `Player`, among the
    /// controller's opponents (with one, there's nothing to choose).
    Opponent,
    /// "As this enters, secretly choose an opponent" (rules 614.12a, 607.2d):
    /// `Opponent`, but only the chooser sees who it is
    /// (`GameObject::player_chosen_secretly_by`) until
    /// `Cost::RevealChosenPlayer` reveals it (701.20a).
    SecretOpponent,
    /// "As this enters, choose a number between `min` and `max`" (rule
    /// 614.12a), or, with no `max`, any number from `min` up ("choose a
    /// number", rule 107.1: an integer): answer `ChooseOption` with the
    /// number; it's the source's last chosen number (607.2d;
    /// `Amount::ChosenNumber`).
    Number {
        min: u32,
        max: Option<u32>,
    },
    /// Rule 508.4: what a creature entering attacking
    /// (`StaticAbility::EntersTappedAndAttacking`) attacks, chosen by its
    /// controller as it enters: answer `ChooseOption` with an index into
    /// the defending player and the planeswalkers and battles it could
    /// attack, in the order the decision's labels list them.
    AttackTarget,
}

impl EnterChoiceKind {
    /// Rule 201.4: the choice is a card name (of any card, or of one with
    /// the stated characteristics, 201.4a).
    pub fn is_card_name(&self) -> bool {
        matches!(
            self,
            EnterChoiceKind::CardName
                | EnterChoiceKind::NonlandCardName
                | EnterChoiceKind::LandCardName
                | EnterChoiceKind::CreatureCardName
                | EnterChoiceKind::ArtifactCardName
                | EnterChoiceKind::NonbasicLandCardName
                | EnterChoiceKind::NotBasicLandCardName
                | EnterChoiceKind::SecondCardName
                | EnterChoiceKind::NonartifactNonlandCardName
                | EnterChoiceKind::NoncreatureNonlandCardName
        )
    }
}
