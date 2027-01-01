//! Who is dealt damage, and the shields that prevent it (rules 120, 615).

use super::{Amount, Effect, Objects, PlayerRef, That};
use crate::target::{FilterZone, ObjectFilter};
use serde::{Deserialize, Serialize};

/// What damage is dealt to (rule 120.1: players, creatures, planeswalkers).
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
#[walk(node = damage_to)]
pub enum DamageTo {
    /// The target (object or player) at this index.
    Target(usize),
    /// "That creature", "that permanent or player": what the trigger event
    /// was about.
    That(That),
    /// Every chosen target, `Amount::Listings` times each for divided
    /// damage (rule 601.2d).
    EachTarget,
    /// Every chosen target from this index on (rules 115.1, 601.2c: the
    /// targets of the later "target" words, "deals damage equal to its
    /// power to each of X target creatures" after "target creature you
    /// control"); an object an earlier word also chose is dealt damage too.
    EachTargetFrom(usize),
    /// These players; the amount is each one's own (`PlayerRef::ThatPlayer`
    /// is the one being dealt it, unless an outer `Effect::ForEachPlayer`
    /// already bound it: "deals damage to each player equal to the number of
    /// creatures that player controls").
    Players(PlayerRef),
    /// Every object matching the filter.
    Each(ObjectFilter),
    /// "The player or planeswalker [it]'s attacking" (rule 508.1b), for the
    /// first object `Objects` denotes (as it is now or last existed); a
    /// creature attacking a battle names nothing.
    WhatItAttacks(Objects),
    /// "Each creature deals damage to itself" (rules 120.1, 120.4a): each
    /// source of a `DealDamage` deals its damage to itself only, all at the
    /// same time. Means nothing elsewhere (a shield protects nothing).
    Itself,
    /// "Each creature deals damage to its controller" (rules 120.1, 120.3,
    /// 120.4a): each source of a `DealDamage` deals its damage to the
    /// player who controls it (as it is, or last existed, 608.2h), all at
    /// the same time, so a player several sources damage is dealt damage
    /// once (603.2c). As the recipient of a redirection ("that damage is
    /// dealt to that source's controller instead", 614.9), the source's
    /// controller as the damage would be dealt. Means nothing elsewhere (a
    /// shield protects nothing).
    ItsController,
    /// "Each Aura attached to a creature deals damage to the creature it's
    /// attached to" (rules 120.1, 120.4a): each source of a `DealDamage`
    /// deals its damage to the permanent it's attached to (as it is, or last
    /// existed, 608.2h), all at the same time. Means nothing elsewhere (a
    /// shield protects nothing).
    WhatItsAttachedTo,
    /// All of these at once ("each creature with flying and each player"):
    /// one instruction dealing its damage to every one of them at the same
    /// time (rule 120.4d). For a `DamageShield`, one shield shared by all
    /// of them ("you and/or permanents you control").
    Several(Vec<DamageTo>),
}

/// The target at that index.
impl From<usize> for DamageTo {
    fn from(index: usize) -> DamageTo {
        DamageTo::Target(index)
    }
}

impl From<That> for DamageTo {
    fn from(that: That) -> DamageTo {
        DamageTo::That(that)
    }
}

impl From<PlayerRef> for DamageTo {
    fn from(who: PlayerRef) -> DamageTo {
        DamageTo::Players(who)
    }
}

/// "Prevent [all / the next N] damage that would be dealt to [to] this turn
/// [by source]" (rules 615.7-615.9) or "... is dealt to [recipient] instead"
/// (rule 614.9): a shield from a resolved spell or ability, until end of
/// turn. Built with `DamageShield::to(..)` and its modifiers, then
/// `.effect()`.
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
pub struct DamageShield {
    /// What it protects. `Target(i)` protects that target, and
    /// `Several(..)` everything listed with one shield (so "the next 2
    /// damage" counts across all of them); rule 615.11: `EachTarget`,
    /// `Players(..)` and `Each(..)` give each player or object its own
    /// shield (`EachTarget` with `Amount::Listings` for a divided amount,
    /// 601.2d). `Each(..)` objects are the ones that match as the shield is
    /// created only for a shield each ("the next N damage that would be
    /// dealt to each creature", 615.11); otherwise they're judged as the
    /// damage would be dealt, later arrivals included (611.2c).
    pub to: DamageTo,
    /// Rule 609.7: only damage from the object this denotes ("a source of
    /// your choice", chosen by an earlier instruction); none, no shield.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Objects>,
    /// Rule 615.9: the damage's source must have these properties as it
    /// would deal the damage (judged ignoring its zone, 609.7c), or the
    /// damage isn't prevented or replaced and the shield isn't used up:
    /// "by sources of the color of your choice", "by unblocked creatures".
    /// The source's choices (its chosen color) are fixed as it's created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recheck: Option<ObjectFilter>,
    /// Only combat (`Some(true)`) or noncombat damage (rule 120.2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combat: Option<bool>,
    /// Rule 615.8: "the next time ... would deal damage": only the next
    /// instance of damage, then the shield ends.
    #[serde(default)]
    pub next_only: bool,
    /// Rule 615.7: "the next N damage": the shield applies to that much
    /// damage in all, then ends; `None` for all of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<Amount>,
    /// What happens to the damage it applies to.
    #[serde(default)]
    pub action: ShieldAction,
    /// Rule 615.5: an additional effect right after the damage is prevented or
    /// replaced, followed for this effect's controller with its source as
    /// "this" and its targets, the damage's source being `Objects::Triggering`
    /// (`PlayerRef::ControllerOf(That::Triggering)` is "that source's
    /// controller") and `Objects::DamageSource`; `Amount::EventAmount` is the
    /// damage prevented (or redirected, or dealt) this way. It doesn't happen
    /// when nothing was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub then: Option<Box<Effect>>,
    /// Rules 615.8 / 120.3: "the next time [source] would deal damage":
    /// damage the source would deal to anything (any player, any
    /// permanent, one that arrives later too), judged as the damage would
    /// be dealt; `to` is then unused. Built with `DamageShield::dealt_by`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_recipient: bool,
}

/// What a `DamageShield` does to the damage it applies to.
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
pub enum ShieldAction {
    /// Rule 615.1a: prevent it.
    #[default]
    Prevent,
    /// "Prevent all but N of that damage" (rule 615.1a).
    PreventAllBut(u32),
    /// "Prevent half that damage, rounded down" (rules 615.1a, 107.1a).
    PreventHalf,
    /// Rule 614.9: "is dealt to [recipient] instead" (a redirection
    /// effect): the recipient is determined as the shield is created (the
    /// first one the `DamageTo` denotes); if it's no longer a creature,
    /// planeswalker or battle on the battlefield when the damage would be
    /// redirected, the shield does nothing.
    RedirectTo(DamageTo),
    /// Rule 614.1a: "instead [that source deals that much damage to you]
    /// and [then]": the damage is dealt unchanged and the shield's `then`
    /// happens (the shield is used up as a prevention shield would be).
    DealtAnyway,
    /// Rule 614.1a: "[then] instead": the damage isn't dealt and the
    /// shield's `then` happens in its place ("the next time damage would be
    /// dealt to target creature this turn, destroy that creature
    /// instead"). A replacement, not prevention: it applies to damage that
    /// can't be prevented too (615.12), and nothing is prevented this way.
    Replaced,
    /// Rules 614.1a / 701.10g: "it deals double that damage instead" (a
    /// replacement, not prevention: unpreventable damage is doubled too).
    Double,
}

impl DamageShield {
    /// "Prevent all damage that would be dealt to [to] this turn".
    pub fn to(to: DamageTo) -> DamageShield {
        DamageShield {
            to,
            source: None,
            recheck: None,
            combat: None,
            next_only: false,
            amount: None,
            action: ShieldAction::Prevent,
            then: None,
            any_recipient: false,
        }
    }
    /// "Prevent all damage [source] would deal this turn" (rules 609.7,
    /// 120.3): to whatever it would deal damage to, players and
    /// permanents alike, including ones that weren't there as the shield
    /// was created. With `.next_time()`, "the next time [source] would
    /// deal damage this turn, prevent that damage" (615.8).
    pub fn dealt_by(source: Objects) -> DamageShield {
        DamageShield {
            any_recipient: true,
            ..DamageShield::to(DamageTo::Several(vec![])).from(source)
        }
    }
    /// "The next N damage" (rule 615.7).
    pub fn next(mut self, amount: Amount) -> DamageShield {
        self.amount = Some(amount);
        self
    }
    /// "The next time ... would deal damage" (rule 615.8).
    pub fn next_time(mut self) -> DamageShield {
        self.next_only = true;
        self
    }
    /// Only damage from the object `source` denotes (rule 609.7).
    pub fn from(mut self, source: Objects) -> DamageShield {
        self.source = Some(source);
        self
    }
    /// Only damage from sources with these properties (rule 615.9).
    pub fn from_sources(mut self, filter: ObjectFilter) -> DamageShield {
        let mut filter = filter;
        filter.zone = FilterZone::Any;
        self.recheck = Some(filter);
        self
    }
    /// Only damage a spell with these properties would deal (rule 615.10):
    /// not what an ability of such a card would deal (112.1).
    pub fn from_spells(mut self, filter: ObjectFilter) -> DamageShield {
        self.recheck = Some(filter);
        self
    }
    /// Only combat damage.
    pub fn combat(mut self) -> DamageShield {
        self.combat = Some(true);
        self
    }
    /// "It deals double that damage instead" (rule 614.1a).
    pub fn double(mut self) -> DamageShield {
        self.action = ShieldAction::Double;
        self
    }
    /// "Prevent all but N of that damage".
    pub fn all_but(mut self, n: u32) -> DamageShield {
        self.action = ShieldAction::PreventAllBut(n);
        self
    }
    /// "Prevent half that damage, rounded down".
    pub fn half(mut self) -> DamageShield {
        self.action = ShieldAction::PreventHalf;
        self
    }
    /// "... is dealt to [recipient] instead" (rule 614.9).
    pub fn redirect_to(mut self, recipient: DamageTo) -> DamageShield {
        self.action = ShieldAction::RedirectTo(recipient);
        self
    }
    /// "Instead [the damage is dealt] and [then]" (rule 614.1a).
    pub fn dealt_anyway(mut self) -> DamageShield {
        self.action = ShieldAction::DealtAnyway;
        self
    }
    /// "[Effect] instead" (rule 614.1a): the damage isn't dealt, the
    /// effect happens.
    pub fn replaced_by(mut self, effect: Effect) -> DamageShield {
        self.action = ShieldAction::Replaced;
        self.then = Some(Box::new(effect));
        self
    }
    /// "... If damage is prevented this way, [effect]" (rule 615.5).
    pub fn then(mut self, effect: Effect) -> DamageShield {
        self.then = Some(Box::new(effect));
        self
    }
    /// The effect creating this shield.
    pub fn effect(self) -> Effect {
        Effect::DamageShield(self)
    }
    /// The effect creating this shield for damage from "a [filter] source
    /// of your choice" (rules 609.7a, 615.9): the source (any object 609.7a
    /// allows: `Predicate::ChoosableDamageSource`) is chosen as the effect
    /// is created, and must still have the stated quality when it would
    /// deal the damage.
    pub fn from_chosen_source(self, filter: ObjectFilter) -> Effect {
        let mut chosen = filter;
        chosen.zone = FilterZone::Any;
        let candidates = chosen
            .clone()
            .with(crate::target::Predicate::ChoosableDamageSource);
        Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, candidates, 1).named("source"),
            self.from(Objects::named("source"))
                .from_sources(chosen)
                .effect(),
        ])
    }
}
