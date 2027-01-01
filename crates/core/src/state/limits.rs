//! What players can't do, and how much of something they may (rule 101.2).

use super::{GameState, SpecialActionGrant};
use crate::ability::{
    Ability, CausedAction, Causes, Keyword, ProposedEvent, Restriction, StaticAbility,
};
use crate::engine::asker::Asker;
use crate::engine::targets;
use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;

impl GameState {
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
    pub(super) fn resolving_cant_cause(&self, what: CausedAction, object: ObjectId) -> bool {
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
}
