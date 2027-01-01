//! The static abilities in force (rule 604).

use super::{GameState, ResolutionContext};
use crate::ability::{Ability, AsksStatic, StaticAbility, Who};
use crate::card::CardDefinition;
use crate::engine::asker::Asker;
use crate::engine::targets;
use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;
use std::sync::Arc;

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
    pub(super) fn active_statics_among(
        &self,
        src: &GameObject,
        card: Arc<CardDefinition>,
    ) -> ActiveStatics {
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
    pub(super) fn functioning<'a>(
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
    pub(super) fn static_players(
        &self,
        src: &GameObject,
        who: &crate::effect::PlayerRef,
    ) -> Vec<PlayerId> {
        let ctx = ResolutionContext::new(src.controller, src.id);
        crate::engine::resolve::players(self, &ctx, *who)
    }

    /// Rule 116.2d: the players who may pay to ignore the effect of `src`'s
    /// `MayIgnore` abilities now and don't yet, each with the costs.
    pub(super) fn ignorable(&self, src: &GameObject) -> Vec<(PlayerId, Vec<crate::ability::Cost>)> {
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

    pub(super) fn could_have_static_asked(&self, pred: AsksStatic) -> bool {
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
    pub(super) fn statics_may_be_granted(&self) -> bool {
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

    pub(super) fn player_statics_asked(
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
}
