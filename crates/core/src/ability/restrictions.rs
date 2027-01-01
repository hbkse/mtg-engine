//! What an object can't do, or must (rules 101.2, 508.1, 509.1).

use super::{Keyword, StaticAbility, TapCost, WhichAbilities, Who};
use crate::effect::{Amount, Condition};
use crate::target::ObjectFilter;
use serde::{Deserialize, Serialize};

/// What a `StaticAbility::Restriction` forbids or requires.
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
#[walk(node = restriction)]
pub enum Restriction {
    CantBlock,
    CantAttackOrBlock,
    CantBeBlocked,
    /// "Can't be blocked by [filter]" (509.1b).
    CantBeBlockedBy(ObjectFilter),
    /// "Attacks each combat if able" (508.1d).
    AttacksEachCombatIfAble,
    /// "All creatures able to block [this creature] do so" (rule 509.1c):
    /// a requirement on each creature that could block it.
    AllAbleToBlockDoSo,
    /// "Can block an additional N creatures each combat": an exception to
    /// rule 509.1a's one attacker per blocker. N is computed for the
    /// restriction's controller with its source as "this" as blockers are
    /// declared ("an additional creature for each Equipment attached to
    /// this creature"); a saved plain number reads as a fixed N. Written
    /// with `Restriction::block_additional(n)` for a fixed N.
    BlockAdditional(#[serde(deserialize_with = "crate::effect::amount_or_number")] Amount),
    /// "Doesn't untap during its controller's untap step" (502.3): never
    /// another player's untap step.
    DoesntUntap,
    /// "Must be blocked [by a creature matching the filter] if able" (rule
    /// 509.1c; by any creature: `Restriction::must_be_blocked_if_able`): one
    /// requirement, obeyed only by such a creature blocking
    /// it; the filter is judged for the restriction's controller with its
    /// source as "this".
    MustBeBlockedByIfAble(ObjectFilter),
    /// "Must be blocked by N or more creatures if able" (rule 509.1c): one
    /// requirement, obeyed only by a declaration in which at least N
    /// creatures block it; fewer obey nothing. "Must be blocked if able, and
    /// must be blocked by two or more creatures if able" is this and
    /// `must_be_blocked_if_able`.
    MustBeBlockedByAtLeastIfAble(u32),
    /// "No more than N creatures can attack [this planeswalker] each
    /// combat" (rule 508.1c: a restriction on the declaration of
    /// attackers), on the permanent being attacked.
    MaxAttackersEachCombat(u32),
    /// "Can't attack" (rule 508.1c: a restriction on declaring attackers;
    /// "can't attack unless ..." is this under `StaticAbility::Conditional`).
    CantAttack,
    /// "Can't attack [you]" (rule 508.1c): can't be declared attacking a
    /// player `Who` describes, relative to the restriction's controller
    /// (a planeswalker isn't a player, 508.1b); with `or_planeswalkers`,
    /// "... or planeswalkers [you] control", nor a planeswalker such a
    /// player controls (a battle may still be attacked).
    CantAttackPlayer {
        who: Who,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        or_planeswalkers: bool,
    },
    /// "Can't attack a player unless [condition about that player]" (rule
    /// 508.1c): as `CantAttackUnlessDefendingPlayer`, the attacked player
    /// being "you" in the condition, but only for attacking the player: a
    /// planeswalker or battle may be attacked whatever its controller or
    /// protector did.
    CantAttackPlayerUnless(crate::effect::Condition),
    /// "May attack only [players and planeswalkers]" (rule 508.1c): it can't
    /// be declared attacking a battle.
    CantAttackBattles,
    /// "Each player may attack only the nearest opponent in the chosen
    /// direction and planeswalkers controlled by that opponent" (rule
    /// 508.1c), on the creatures that attack: with a direction chosen for
    /// the restriction's source, such a creature can't attack anything
    /// else, a battle included. With none chosen it says nothing.
    AttacksOnlyInChosenDirection,
    /// "Can't attack [planeswalkers matching the filter]" (rule 508.1c: a
    /// restriction on what each may be declared attacking, 508.1b), the
    /// filter matched against the planeswalker or battle attacked, for the
    /// restriction's controller with its source as "this" ("can't attack
    /// Jaces you control"). Players, and the permanents it doesn't match,
    /// may still be attacked.
    CantAttackPermanent(ObjectFilter),
    /// "Attacks [a player other than you] if able" (rule 508.1d: one
    /// requirement, obeyed only by attacking a player `Who` describes,
    /// relative to the restriction's controller): when it can attack such a
    /// player without a cost it must; attacking a planeswalker or battle
    /// instead doesn't obey it, and it asks nothing when no such player can
    /// be attacked for free.
    AttacksPlayerIfAble(Who),
    /// "Attacks [a player `whom` describes] this turn if able" (rule
    /// 508.1d): required until it has once been declared as an attacker
    /// (attacking such a player) since the effect began, so not again in an
    /// additional combat phase. Written with
    /// `Restriction::attacks_this_turn_if_able()` or
    /// `Restriction::attacks_player_this_turn_if_able(who)`.
    AttacksThisTurnIfAble {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        whom: Option<Who>,
        /// How many events of the turn came before the effect
        /// (`History::this_turn`), noted as it begins.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        since: Option<u32>,
    },
    /// "Can't be blocked by more than N creatures" (rule 509.1b: a
    /// restriction on the declaration of blockers as a whole).
    MaxBlockers(u32),
    /// "Can't block [creatures matching the filter]" (rule 509.1b), the
    /// filter matched against the attacker ("can't block creatures you
    /// control", "can't block non-Spirit creatures"). "Can block only
    /// creatures with [quality]" is `Restriction::can_block_only`.
    CantBlockCreatures(ObjectFilter),
    /// "Can't become untapped" (rules 701.26b, 101.2: the "can't" wins over
    /// anything that would untap it, the untap step, an effect or a {Q}
    /// cost, which then can't be paid).
    CantBecomeUntapped,
    /// "Can't phase out" (rules 702.26b, 101.2: the "can't" wins over its
    /// own phasing, an effect that would phase it out, and phasing out
    /// indirectly with what it's attached to, 702.26g).
    CantPhaseOut,
    /// "Can't crew Vehicles" (rules 702.122a, 101.2) / "can't saddle
    /// Mounts" (702.171a): it can't be tapped to pay that cost.
    CantTapFor(TapCost),
    /// "Can't be sacrificed" (rules 701.21a, 101.2: the "can't" wins over
    /// any instruction to sacrifice it, which then does nothing to it; it
    /// can't be chosen to be sacrificed, nor pay a sacrifice cost).
    CantBeSacrificed,
    /// "Can't be beamed up" (rule 702.196b): its controller can't return
    /// it to its owner's hand to pay a beam me up cost.
    CantBeBeamedUp,
    /// "Can't attack unless at least N other [filter] creatures attack"
    /// (rule 508.1c: a restriction judged on the declaration as a whole):
    /// "can't attack alone" (506.5) is one other creature, "can't attack
    /// unless a creature with greater power also attacks" one other
    /// creature with greater power. `others` is judged for the
    /// restriction's controller with its source as "this".
    CantAttackUnlessOthersAttack {
        at_least: u32,
        others: ObjectFilter,
    },
    /// "Can't block unless at least N other [filter] creatures block" (rule
    /// 509.1b, the declaration as a whole): "can't block alone" (506.5) is
    /// one other creature.
    CantBlockUnlessOthersBlock {
        at_least: u32,
        others: ObjectFilter,
    },
    /// "Can only attack alone" (rules 506.5, 508.1c): if it attacks, it's
    /// the only creature declared as an attacker.
    AttacksOnlyAlone,
    /// "Can't be blocked except by N or more creatures" (rule 509.1b: a
    /// restriction on the declaration of blockers as a whole).
    MinBlockers(u32),
    /// "Can't be blocked unless all creatures defending player controls
    /// block it" (rule 509.1b: a restriction on the declaration of
    /// blockers as a whole): a declaration blocking it is legal only if
    /// every creature the blocking player controls blocks it.
    CantBeBlockedUnlessAllBlock,
    /// "Blocks [this turn / each combat] if able" (rule 509.1c: a
    /// requirement): it blocks some attacking creature if it can.
    BlocksIfAble,
    /// "Blocks [each attacking creature / that creature] if able" (rule
    /// 509.1c): one requirement for each attacker matching the filter it
    /// could block.
    BlocksEachIfAble(ObjectFilter),
    /// "Can't be regenerated" (rule 701.19c): regeneration shields aren't
    /// applied to it.
    CantBeRegenerated,
    /// "Can't be destroyed by lethal damage unless lethal damage dealt by a
    /// single source is marked on it" (an exception to rule 704.5g).
    LethalDamageOnlyFromOneSource,
    /// "Assigns no combat damage" (an exception to rule 510.1a): it assigns
    /// none, and so deals none (510.2).
    AssignsNoCombatDamage,
    /// "Its activated abilities [with {T} in their costs] can't be
    /// activated" (rules 602.5, 101.2: a prohibited ability can't even begin
    /// to be activated), mana abilities included; with `activators`, only by
    /// those players, relative to the restriction's controller ("your
    /// opponents can't activate abilities of artifacts, creatures, or
    /// enchantments"). In a static ability the filter covers sources in any
    /// zone unless it names one (113.6). Written with
    /// `StaticAbility::cant_be_activated` and its refinements, or
    /// `Restriction::abilities_cant_be_activated`.
    AbilitiesCantBeActivated {
        /// Only abilities with {T} in their activation costs (107.5).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        tap_cost_only: bool,
        #[serde(default = "Who::any", skip_serializing_if = "Who::is_any")]
        activators: Who,
        /// Which abilities, by kind ("unless they're mana abilities",
        /// "loyalty abilities").
        #[serde(default, skip_serializing_if = "WhichAbilities::is_included")]
        abilities: WhichAbilities,
    },
    /// "Can block any number of creatures" (an exception to rule 509.1a's
    /// one attacker per blocker).
    BlockAnyNumber,
    /// "Can't attack unless defending player [condition]" (rule 508.1c):
    /// "... is poisoned" (122.1f), "... controls an Island"
    /// (`Restriction::cant_attack_unless_defending_player_controls`). The condition is judged with the
    /// defending player as "you" (the controller of the planeswalker or
    /// battle's protector it would attack, 506.2) and the restriction's
    /// source as "this".
    CantAttackUnlessDefendingPlayer(Condition),
    /// "Attacks if able if [a filter creature] attacks" (rule 508.1d: a
    /// requirement that applies only when its condition is met by the
    /// declaration itself): when any creature matching the filter (judged
    /// for the restriction's controller with its source as "this") is
    /// declared as an attacker, this creature attacks if able. "If a
    /// creature an opponent controls attacks, all creatures that opponent
    /// controls attack if able" gives every such creature this
    /// requirement.
    AttacksIfAbleIfAnyAttacks(ObjectFilter),
    /// "Attacks [that planeswalker] if able" (rule 508.1d: a requirement):
    /// if it can attack a planeswalker matching the filter (judged for the
    /// restriction's controller, with its source as "this": "attacks
    /// Gideon if able" from Gideon's effect is `ObjectFilter::attached_self`),
    /// it attacks one.
    AttacksPlaneswalkerIfAble(ObjectFilter),
    /// "Is goaded" (rule 701.15b): a designation of the permanent for as long
    /// as the effect lasts, by the restriction's controller. It attacks each
    /// combat if able and attacks a player other than that player if able
    /// (508.1d: two requirements for each player it's goaded by, 701.15c-d).
    /// "Goad [it]" is `Effect::goad` (`mechanics::goad`).
    Goaded,
    /// "Can't be turned face up" (rules 708.7, 101.2: the "can't" wins over
    /// the special action, whatever cost it would pay, 116.2b, and over an
    /// effect turning it face up, 708.8).
    CantBeTurnedFaceUp,
    /// "Can't become suspected" (rules 701.60a, 101.2: the "can't" wins
    /// over any instruction to suspect it, which then does nothing to it).
    CantBecomeSuspected,
    /// "Can't be equipped" (rules 301.5c, 701.3a): no Equipment can be
    /// attached to it, though an equip ability can still target it, and one
    /// attached to it becomes unattached (704.5n).
    CantBeEquipped,
    /// "Can't transform" (rules 701.27a, 101.2: the "can't" wins over any
    /// instruction or rule that would transform it, which then does nothing
    /// to it).
    CantTransform,
    /// "Can block [attackers] as though it had reach" (rules 702.17b,
    /// 509.1b): an exception to flying's blocking restriction (702.9b) for
    /// the attackers matching the filter only.
    BlockAsThoughReach(ObjectFilter),
    /// "Can block creatures with [evasion ability] as though they didn't
    /// have [it]" (rule 509.1b): an exception to that evasion ability's
    /// blocking restriction for this blocker (shadow, 702.28b; landwalk,
    /// 702.14c, every kind of it).
    BlockAsThoughAttackersLacked(Evasion),
}

/// An evasion ability a blocker may ignore
/// (`Restriction::BlockAsThoughAttackersLacked`).
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum Evasion {
    /// Shadow (rule 702.28b): only the attacker's shadow is ignored; a
    /// blocker with shadow still can't block a creature without it.
    Shadow,
    /// Every landwalk ability (rule 702.14c).
    Landwalk,
    /// One kind of landwalk (rules 702.14a, 702.14c): "as though they
    /// didn't have plainswalk" is `LandwalkOf(Keyword::Plainswalk)`.
    /// Another landwalk of the attacker still counts.
    LandwalkOf(Keyword),
}

impl Restriction {
    /// "Attacks this turn if able" (rule 508.1d).
    pub fn attacks_this_turn_if_able() -> Restriction {
        Restriction::AttacksThisTurnIfAble {
            whom: None,
            since: None,
        }
    }
    /// "Attacks [you] this turn if able" (rule 508.1d), `who` relative to
    /// the effect's controller.
    pub fn attacks_player_this_turn_if_able(who: Who) -> Restriction {
        Restriction::AttacksThisTurnIfAble {
            whom: Some(who),
            since: None,
        }
    }
    /// "Its activated abilities can't be activated" (rules 602.5, 101.2),
    /// mana abilities included.
    pub fn abilities_cant_be_activated() -> Restriction {
        Restriction::AbilitiesCantBeActivated {
            tap_cost_only: false,
            activators: Who::Any,
            abilities: WhichAbilities::Included,
        }
    }
    /// "Can block an additional N creatures each combat" (rule 509.1a), N
    /// fixed.
    pub fn block_additional(n: u32) -> Restriction {
        Restriction::BlockAdditional(Amount::Fixed(n as i32))
    }
    /// "Must be blocked if able" (rule 509.1c), by any creature.
    pub fn must_be_blocked_if_able() -> Restriction {
        Restriction::MustBeBlockedByIfAble(ObjectFilter::creature())
    }
    /// "Can't attack [you]" (rule 508.1c); planeswalkers may be attacked.
    pub fn cant_attack_player(who: Who) -> Restriction {
        Restriction::CantAttackPlayer {
            who,
            or_planeswalkers: false,
        }
    }
    /// "Can't attack [you] or planeswalkers [you] control" (rule 508.1c).
    pub fn cant_attack_player_or_planeswalkers(who: Who) -> Restriction {
        Restriction::CantAttackPlayer {
            who,
            or_planeswalkers: true,
        }
    }
    /// "Can't attack unless defending player controls [filter]" (rule
    /// 508.1c): it can't attack a player, or a planeswalker of a player,
    /// who controls no such permanent.
    pub fn cant_attack_unless_defending_player_controls(filter: ObjectFilter) -> Restriction {
        Restriction::CantAttackUnlessDefendingPlayer(Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: crate::effect::Objects::Matching(filter.you_control()),
                what: crate::effect::Aggregate::Count,
            },
            n: 1,
        })
    }
    /// "Can't attack alone" (rules 506.5, 508.1c).
    pub fn cant_attack_alone() -> Restriction {
        Restriction::CantAttackUnlessOthersAttack {
            at_least: 1,
            others: ObjectFilter::creature(),
        }
    }
    /// "Can't block alone" (rules 506.5, 509.1b).
    pub fn cant_block_alone() -> Restriction {
        Restriction::CantBlockUnlessOthersBlock {
            at_least: 1,
            others: ObjectFilter::creature(),
        }
    }
    /// "Creatures with [plainswalk] can be blocked as though they didn't
    /// have [plainswalk]" (rules 609.4, 702.14c), on every creature that
    /// could block.
    pub fn can_be_blocked_as_though_without(landwalk: Keyword) -> StaticAbility {
        StaticAbility::Restriction {
            filter: ObjectFilter::creature(),
            restriction: Restriction::BlockAsThoughAttackersLacked(Evasion::LandwalkOf(landwalk)),
        }
    }
    /// "Can block only creatures with [quality]" (rule 509.1b): can't block
    /// any creature that doesn't match.
    pub fn can_block_only(attackers: ObjectFilter) -> Restriction {
        Restriction::CantBlockCreatures(ObjectFilter::creature().except(attackers))
    }
}
