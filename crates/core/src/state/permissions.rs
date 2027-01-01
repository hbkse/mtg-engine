//! Permissions to play cards and take special actions (rules 116, 601.3).

use super::{AllowedCost, GameState, is_one_play, one_play};
use crate::ability::{Ability, Cost, Restriction, StaticAbility};
use crate::card::CardDefinition;
use crate::engine::asker::Asker;
use crate::engine::targets;
use crate::ids::{ObjectId, PlayerId};
use crate::target::Target;
use crate::zone::Zone;
use serde::{Deserialize, Serialize};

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
pub(super) fn taps_or_filter<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<TapsForMana, D::Error> {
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

impl GameState {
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
}
