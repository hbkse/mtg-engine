//! What a resolving spell or ability knows (rule 608.2h): its targets,
//! the objects and players its instructions refer to, amounts and
//! conditions.

use crate::effect::{
    Aggregate, Amount, CardSource, Condition, Effect, Objects, PlayerRef, Quantity, That,
};
use crate::engine::asker::Asker;
use crate::engine::targets;
use crate::ids::{ObjectId, PlayerId};
use crate::name::Name;
use crate::object::GameObject;
use crate::state::{GameState, Outcome, ResolutionContext};
use crate::target::{ControllerFilter, LastObjects, ObjectFilter, Predicate, Target};
use crate::zone::Zone;
use std::collections::VecDeque;

/// What a resolution did "this way" (`ResolutionContext::done_this_way`).
pub(crate) enum ThisWay {
    /// The objects it did it to.
    To(Vec<ObjectId>),
    /// All but these.
    NotTo(Vec<ObjectId>),
}

impl ResolutionContext {
    /// The objects the spell or ability that is the object at target index
    /// `i` targets (rule 115.1): for the spell or ability that triggered
    /// this ability, the ones it targeted as this ability triggered (rules
    /// 603.10a / 115.7: even if they changed or it left the stack since);
    /// otherwise its targets as they are now.
    pub(crate) fn targets_of(&self, s: &GameState, spell: &Objects) -> Vec<ObjectId> {
        let Some(id) = first_object(self, spell) else {
            return vec![];
        };
        if let Some(recorded) = &self.triggering_targets
            && recorded.of == id
        {
            return recorded.targets.clone();
        }
        s.stack
            .iter()
            .find(|e| e.source_object() == id)
            .map(|e| {
                e.targets
                    .iter()
                    .filter_map(|t| match t {
                        Target::Object(id) => Some(*id),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Rules 701.3a-b / 303.4c: the other permanents the Aura or Equipment
    /// `aura` could become attached to.
    fn attachable_by(&self, s: &GameState, aura: ObjectId) -> Vec<ObjectId> {
        let Some(aura) = s.object(aura) else {
            return vec![];
        };
        s.battlefield
            .iter()
            .copied()
            .filter(|t| aura.attached_to != Some(*t))
            .filter(|t| {
                // Rule 303.4: judged for the player who'll control it: an
                // Aura card elsewhere is put onto the battlefield under this
                // effect's controller's control.
                let controller = if aura.is_on_battlefield() {
                    aura.controller
                } else {
                    self.controller
                };
                crate::engine::targets::can_attach(s, aura.id, *t, controller, false)
            })
            .collect()
    }

    pub(crate) fn new(controller: PlayerId, source: ObjectId) -> Self {
        ResolutionContext {
            rolling: None,
            source_transformations: None,
            triggering_targets: None,
            granted_by: None,
            controller,
            source,
            source_as_it_is: false,
            targets: vec![],
            x: 0,
            kicked: 0,
            mana_choice: None,
            replaced_mana_choice: None,
            event_amount: 0,
            event_excess: 0,
            event_mana: vec![],
            votes: vec![],
            event_counters: vec![],
            prevented: 0,
            last_sacrificed: None,
            paid_for_cost: vec![],
            last_excess: 0,
            known: vec![],
            last_moved: vec![],
            last_chosen: vec![],
            tracked: vec![],
            last_tapped: vec![],
            last_put_on: vec![],
            copied: vec![],
            last_damaged: vec![],
            last_revealed: vec![],
            last_count: None,
            listings: 1,
            affected: None,
            that_player: None,
            ability_index: None,
            ability_identity: None,
            triggered_keyword: None,
            all_targets: None,
            chosen_targets: vec![],
            tapped_for_mana: false,
            mana_produced: vec![],
            mana_spent: vec![],
            mana_paid: vec![],
            mana_lost: vec![],
            coin_tails: vec![],
            who_do: vec![],
            friends: vec![],
            foes: vec![],
            settled_coins: vec![],
            flips_won: 0,
            mana_spent_snow: vec![],
            mana_spent_sources: vec![],
            ride_along: 0,
            roles: Default::default(),
            target_window_start: 0,
            target_instances: vec![],
            immediate: false,
            chooser: None,
            performer: None,
            performers: vec![],
            mana_combination: vec![],
            mana_player: None,
            mana_chosen: None,
            applied_replacements: vec![],
            simultaneous: None,
            damage_source: None,
            chosen_creature_type: None,
            types_chosen: vec![],
            chosen_name: None,
            chosen_names: vec![],
            chosen_color: None,
            chosen_colors: vec![],
            chosen_number: None,
            secret_numbers: vec![],
            guessed_number: None,
            cast_this_way: vec![],
            cast_before_searching: None,
            spell: false,
            triggered: false,
            countered: vec![],
            this_found: None,
            events_from: None,
            process_from: None,
            process: None,
            text: None,
            created_by: None,
        }
    }

    /// Which of its source's abilities is resolving, whatever others the
    /// source gains or loses.
    pub(crate) fn this_ability(&self) -> Option<crate::object::AbilityIdentity> {
        self.ability_identity.clone().or(self
            .ability_index
            .map(crate::object::AbilityIdentity::Index))
    }

    /// The targets chosen for the spell or ability (or, while one of several
    /// modes resolves, that mode's), without the creator's that follow a
    /// delayed or reflexive trigger's own.
    pub(super) fn chosen_targets(&self) -> &[Option<Target>] {
        if self.all_targets.is_some() {
            return &self.targets;
        }
        &self.targets[..self.targets.len().saturating_sub(self.ride_along)]
    }

    /// Rules 603.2 / 603.4: the player a triggered ability triggered on
    /// ("that player"): the one the event was about, or a player it was
    /// about as its object.
    pub(crate) fn triggering_player(&self) -> Option<PlayerId> {
        if let Some(p) = self.roles.player {
            return Some(p);
        }
        for t in [self.roles.other, self.roles.object].into_iter().flatten() {
            if let Target::Player(p) = t {
                return Some(p);
            }
        }
        None
    }

    /// What the instruction of that name did, if it was followed.
    pub(crate) fn known(&self, name: Name) -> Option<&Outcome> {
        self.known.iter().find(|(n, _)| *n == name).map(|(_, o)| o)
    }

    /// Gives `outcome` that name, in place of what had it.
    pub(crate) fn call(&mut self, name: Name, outcome: Outcome) {
        match self.known.iter_mut().find(|(n, _)| *n == name) {
            Some((_, o)) => *o = outcome,
            None => self.known.push((name, outcome)),
        }
    }

    /// What `token`, created while this resolves, was created as a copy of
    /// (`Objects::CopiedBy`).
    fn copied_by(&self, token: ObjectId) -> Option<ObjectId> {
        let pair = self.copied.iter().find(|(made, _)| *made == token);
        pair.map(|(_, original)| *original)
    }

    /// `Effect::StartNaming`: forgets what the last instructions did, so
    /// that what's there at the `Effect::Name` is what the one between did.
    pub(super) fn start_naming(&mut self) {
        self.tracked.clear();
        self.last_moved.clear();
        self.last_chosen.clear();
        self.last_damaged.clear();
        self.last_revealed.clear();
        self.last_tapped.clear();
        self.last_put_on.clear();
        self.last_count = None;
        self.last_excess = 0;
    }

    /// `Effect::Name` / `Effect::JoinName`: gives what the instructions
    /// since `start_naming` did that name.
    pub(super) fn name_done(&mut self, name: &Effect) {
        match name {
            Effect::Name(name) => self.call(*name, self.done_since()),
            Effect::JoinName(name) => {
                let mut all = self.known(*name).cloned().unwrap_or_default();
                all.join(self.done_since());
                self.call(*name, all);
            }
            _ => {}
        }
    }

    /// What the instructions since `start_naming` did.
    pub(super) fn done_since(&self) -> Outcome {
        // Rule 608.2c: an instruction that did nothing left nothing to refer
        // to, whatever was looked at or chosen on the way.
        if self.last_count == Some(0) {
            return Outcome::default();
        }
        let objects = [
            &self.tracked,
            &self.last_moved,
            &self.last_chosen,
            &self.last_damaged,
            &self.last_revealed,
            &self.last_tapped,
            &self.last_put_on,
        ]
        .into_iter()
        .find(|o| !o.is_empty())
        .cloned()
        .unwrap_or_default();
        let moved = !objects.is_empty() && objects == self.last_moved;
        Outcome {
            count: self.last_count.unwrap_or(objects.len() as i32),
            objects,
            excess: self.last_excess,
            moved,
        }
    }

    /// Rule 400.7j: `old`, moved to a public zone, is found as the object
    /// it became by whatever here refers to it.
    pub(crate) fn follow(&mut self, old: ObjectId, new: ObjectId) {
        for t in self.targets.iter_mut().flatten() {
            if *t == Target::Object(old) {
                *t = Target::Object(new);
            }
        }
        self.roles.replace(old, new);
    }

    /// Rule 608.2k: the object a triggered ability triggered on
    /// (`Objects::Triggering`).
    pub(super) fn triggering_object(&self) -> Option<ObjectId> {
        match self.roles.object {
            Some(Target::Object(id)) => Some(id),
            _ => None,
        }
    }

    /// The object a triggered ability's words call by that name.
    pub(crate) fn that(&self, that: That) -> Option<ObjectId> {
        match that {
            That::Triggering => self.triggering_object(),
            That::TriggeringOther => match self.roles.other {
                Some(Target::Object(id)) => Some(id),
                _ => None,
            },
            That::Called(name) => self.known(name).and_then(|o| o.objects.first().copied()),
        }
    }

    /// Records a permanent `player` sacrificed while this resolves. When
    /// several players sacrifice for one instruction ("each player
    /// sacrifices", rule 101.4), "if you sacrificed a permanent this way" and
    /// "the sacrificed permanent" mean the controller's own, so an opponent's
    /// sacrifice doesn't replace it.
    pub(super) fn record_sacrifice(&mut self, s: &GameState, player: PlayerId, card: ObjectId) {
        let own_recorded = self
            .last_sacrificed
            .and_then(|id| s.last_known_object(id))
            .is_some_and(|o| o.controller == self.controller);
        if player == self.controller || !own_recorded {
            self.last_sacrificed = Some(card);
        }
    }

    pub(super) fn target(&self, index: usize) -> Option<Target> {
        self.targets.get(index).copied().flatten()
    }

    /// Rule 608.2b: the object chosen for the target at this index, even
    /// one that has since become an illegal target, for a part of the
    /// effect that only refers to it ("another target creature blocks it")
    /// without affecting it or reading its information. The spell doesn't
    /// act on that object, but other parts of the effect still refer to
    /// it; once it has left its zone it's a new object (400.7), so it's
    /// none.
    pub(super) fn object_target_as_chosen(&self, s: &GameState, index: usize) -> Option<ObjectId> {
        if let Some(id) = self.object_target(index) {
            return Some(id);
        }
        match self.chosen_targets.get(self.target_window_start + index) {
            Some(Target::Object(id)) if s.object(*id).is_some() => Some(*id),
            _ => None,
        }
    }

    pub(super) fn object_target(&self, index: usize) -> Option<ObjectId> {
        match self.target(index) {
            Some(Target::Object(id)) => Some(id),
            _ => None,
        }
    }

    pub(super) fn player_target(&self, index: usize) -> Option<PlayerId> {
        match self.target(index) {
            Some(Target::Player(p)) => Some(p),
            _ => None,
        }
    }

    /// The player a filter's `c` names when only this resolution knows it
    /// ("target player", "that player"); `None` for any other, or for one
    /// it has none for.
    pub(crate) fn player_named(&self, s: &GameState, c: ControllerFilter) -> Option<PlayerId> {
        match c {
            ControllerFilter::TargetPlayer(i) => self.player_target(i),
            // Rule 115.1: that player, or that planeswalker's controller.
            ControllerFilter::TargetPlayerOrController(i) => self.player_target(i).or_else(|| {
                self.object_target(i)
                    .and_then(|id| s.last_known_object(id))
                    .map(|o| o.controller)
            }),
            ControllerFilter::ThatPlayer => self.that_player,
            ControllerFilter::ControllerOf(that) => {
                self.that(that).and_then(|id| controller_of(s, self, id))
            }
            // Rule 603.4: "if that player ..." in an intervening "if"
            // (judged as it triggers and as it resolves).
            ControllerFilter::TriggeringPlayer => self.triggering_player(),
            _ => None,
        }
    }

    /// The objects a predicate that is a reference to this resolution
    /// stands for ("that creature", "the cards milled this way"); `None`
    /// for any other predicate.
    pub(crate) fn named_objects(&self, s: &GameState, p: &Predicate) -> Option<Vec<ObjectId>> {
        Some(match p {
            // Rule 608.2h: the object is identified by what it was, so once
            // it has left its zone its new object isn't it (400.7).
            Predicate::IsTarget(i) => self.object_target(*i).into_iter().collect(),
            // Rule 115.1: "each of those [targets]": every object chosen as
            // a target (a target that became illegal isn't one, 608.2b).
            Predicate::AmongTargets => self
                .chosen_targets()
                .iter()
                .flatten()
                .filter_map(|t| match t {
                    Target::Object(id) => Some(*id),
                    _ => None,
                })
                .collect(),
            // Rules 701.3a-b / 303.4c: the other permanents that Aura could
            // become attached to.
            Predicate::AttachableBy(i) => self
                .object_target(*i)
                .map(|aura| self.attachable_by(s, aura))
                .unwrap_or_default(),
            // Rules 701.3a-b / 303.4: the permanents each of them could
            // become attached to.
            Predicate::AttachableByAll(what) => {
                let mut hosts: Option<Vec<ObjectId>> = None;
                for (aura, _) in objects(s, self, what) {
                    let can = self.attachable_by(s, aura);
                    hosts = Some(match hosts {
                        None => can,
                        Some(hosts) => hosts.into_iter().filter(|h| can.contains(h)).collect(),
                    });
                }
                hosts?
            }
            // Rule 106.7: each permanent that could produce a type of mana
            // one of them could.
            Predicate::CouldProduceTypeOf(what) => {
                let types: Vec<crate::mana::ManaType> = objects(s, self, what)
                    .iter()
                    .flat_map(|(id, _)| s.could_produce(*id))
                    .collect();
                s.permanents()
                    .map(|o| o.id)
                    .filter(|id| s.could_produce(*id).iter().any(|m| types.contains(m)))
                    .collect()
            }
            // Rule 611.3a: the object the static ability's effect is being
            // applied to.
            Predicate::Affected => self.affected.into_iter().collect(),
            // Rule 115.1: the objects that spell or ability targets, as its
            // targets are now (115.7: they may have changed).
            Predicate::TargetedBy(spell) => self.targets_of(s, spell),
            // Rule 608.2k: "it", "that creature".
            Predicate::Is(what) => objects(s, self, what)
                .into_iter()
                .map(|(id, _)| id)
                .collect(),
            Predicate::Became(what) => {
                // Cards named by id are looked for as they were: a card in
                // exile leaves no last known information `object_ids` could
                // find it by once it has moved.
                let before = match what {
                    Objects::Matching(f) => match f.all.as_slice() {
                        [Predicate::ObjectIn(ids)] => ids.clone(),
                        _ => object_ids(s, self, what),
                    },
                    _ => object_ids(s, self, what),
                };
                s.objects
                    .values()
                    .filter(|o| {
                        !matches!(o.zone, Zone::Library(_) | Zone::Hand(_))
                            && before.iter().any(|was| o.came_from(*was))
                    })
                    .map(|o| o.id)
                    .collect()
            }
            // "Cards milled this way", "other than the one just created".
            Predicate::Last(last) => match last {
                LastObjects::Sacrificed => self.last_sacrificed.into_iter().collect(),
                LastObjects::Moved => self.last_moved.clone(),
                LastObjects::Chosen => self.last_chosen.clone(),
                LastObjects::Damaged => self.last_damaged.clone(),
                LastObjects::Tracked => self.tracked.clone(),
                // Rule 400.7j: an object in a public zone that one of the
                // tracked objects became by moving once.
                LastObjects::TrackedBecame => s
                    .objects
                    .values()
                    .filter(|o| {
                        !matches!(o.zone, Zone::Library(_) | Zone::Hand(_))
                            && self.tracked.iter().any(|was| o.came_from(*was))
                    })
                    .map(|o| o.id)
                    .collect(),
            },
            // Rule 201.5a: the object that granted the ability.
            Predicate::Source(crate::target::SourceRelation::Granter) => vec![self.granted_by?],
            Predicate::EventsThisTurn {
                window: crate::event::Window::ThisResolution,
                ..
            } => match self.done_this_way(s, p) {
                ThisWay::To(ids) => ids,
                ThisWay::NotTo(_) => return None,
            },
            _ => return None,
        })
    }

    /// Rule 608.2c: the objects this resolution did something to "this way",
    /// for a `Predicate::EventsThisTurn` over `Window::ThisResolution`.
    pub(crate) fn done_this_way(&self, s: &GameState, p: &Predicate) -> ThisWay {
        let Predicate::EventsThisTurn {
            event,
            role,
            min,
            max,
            window,
        } = p
        else {
            return ThisWay::To(vec![]);
        };
        let as_source = *role == crate::target::EventRole::Source;
        let asker = Asker::of(self);
        let in_range = |n: u32| n >= *min && max.is_none_or(|m| n <= m);
        let (inside, outside): (Vec<ObjectId>, Vec<ObjectId>) =
            crate::engine::history::objects_in(s, *window, as_source, asker)
                .into_iter()
                .partition(|id| {
                    in_range(crate::engine::history::count_with(
                        s, event, *window, *id, as_source, asker,
                    ) as u32)
                });
        // An object no event is about had none.
        if in_range(0) {
            ThisWay::NotTo(outside)
        } else {
            ThisWay::To(inside)
        }
    }

    /// "With the same name as that permanent" (last known information).
    pub(crate) fn target_named(
        &self,
        s: &GameState,
        i: usize,
    ) -> Option<std::sync::Arc<crate::card::CardDefinition>> {
        self.named(s, &Objects::Target(i))
    }

    /// The first of those objects.
    pub(crate) fn first_of(&self, what: &Objects) -> Option<ObjectId> {
        first_object(self, what)
    }

    /// The first of those objects, whose names are asked about (rule
    /// 201.2a), as it is or last existed.
    pub(crate) fn named(
        &self,
        s: &GameState,
        what: &Objects,
    ) -> Option<std::sync::Arc<crate::card::CardDefinition>> {
        first_object(self, what).and_then(|id| {
            // Rule 708.2a: a face-down permanent has no name.
            s.object(id)
                .filter(|o| o.is_on_battlefield())
                .and_then(|_| s.characteristics_arc(id))
                .or_else(|| s.last_known_object(id).map(|o| o.card.clone()))
        })
    }

    /// Rules 201.2a / 611.2c: having a name in common with the first of those
    /// objects, its names fixed as they are or last were.
    pub(crate) fn same_name_as(&self, s: &GameState, what: &Objects) -> Predicate {
        let Some(card) = self.named(s, what) else {
            return Predicate::Name(String::new());
        };
        let own = Predicate::Name(card.name.clone());
        if !card.all_nonlegendary_creature_names {
            return own;
        }
        Predicate::AnyOf(
            [own, Predicate::NonlegendaryCreatureName]
                .map(|p| ObjectFilter::in_zone(crate::target::FilterZone::Any).with(p))
                .to_vec(),
        )
    }

    /// Rule 702.47a: the names of the cards spliced onto that spell, which
    /// has their text (as it last existed, 608.2h).
    pub(crate) fn names_spliced_onto_target(&self, s: &GameState, i: usize) -> Vec<String> {
        self.object_target(i)
            .and_then(|id| s.last_known_object(id))
            .map(|spell| crate::mechanics::splice::spliced_names(&spell.card))
            .unwrap_or_default()
    }

    /// Rules 608.2d / 607.2d: while "that player" is bound, "the name they
    /// chose" when each player chose one as this resolved ("each player
    /// chooses a card name. Then each player reveals ... If the card a
    /// player revealed has the name they chose"); otherwise the name chosen
    /// as this resolves ("choose a card name. Search ... for cards with that
    /// name"), kept by the resolution even when its source is gone (exiled
    /// to pay its cost); with none chosen, the source's (an "as this enters"
    /// choice) is meant.
    pub(crate) fn name_chosen(&self) -> Option<&String> {
        self.that_player
            .and_then(|p| self.chosen_names.iter().find(|(q, _)| *q == p))
            .map(|(_, name)| name)
            .or(self.chosen_name.as_ref())
    }
}

/// Evaluates a condition for `player` ("you") and `source` ("this").
pub(crate) fn condition_holds(
    s: &GameState,
    condition: &Condition,
    player: PlayerId,
    source: Option<ObjectId>,
    kicked: bool,
) -> bool {
    let mut ctx = ResolutionContext::new(player, source.unwrap_or(ObjectId(u32::MAX)));
    // Rule 702.33f: which kicker costs were paid, when the source knows.
    ctx.kicked = source
        .and_then(|id| s.object(id))
        .map(|o| o.kicked_with)
        .filter(|k| *k != 0 && kicked)
        .unwrap_or(u32::from(kicked));
    // Rule 107.3m: "if X is ..." in its own static abilities means the X
    // of the spell it was (as for `GameState::evaluate_amount`).
    ctx.x = source.and_then(|id| s.object(id)).map_or(0, |o| o.x);
    condition_holds_with(s, condition, &ctx)
}

/// Rules 601.2a / 601.2i: "this" as the spell (or the permanent it became)
/// that "you" cast, as it is or last existed; `None` if it wasn't cast (a
/// copy, 707.10), or another player cast it and you've gained control of it
/// since. (A spell saved before who cast it was recorded is its controller's.)
fn cast_by_you<'a>(
    s: &'a GameState,
    ctx: &ResolutionContext,
) -> Option<&'a crate::object::GameObject> {
    s.last_known_object(ctx.source)
        .filter(|o| o.cast && o.cast_by.is_none_or(|p| p == ctx.controller))
}

/// `condition_holds` with the full context of a resolving spell or ability
/// (its targets, X, what it sacrificed), for conditions about "it".
pub(crate) fn condition_holds_with(
    s: &GameState,
    condition: &Condition,
    ctx: &ResolutionContext,
) -> bool {
    let player = ctx.controller;
    match condition {
        // Rules 700.1 / 603.10: a look back at the window's events.
        // Rule 608.2c: references to this resolution inside the pattern
        // ("shares a card type with the card you discarded [this way]")
        // are bound first.
        Condition::Happened { event, window } => crate::engine::history::happened(
            s,
            event,
            *window,
            crate::engine::asker::Asker::of(ctx),
        ),
        Condition::WouldResolvingCause { spell, event } => {
            objects(s, ctx, spell).into_iter().any(|(spell, _)| {
                crate::engine::suppose::resolving_would_cause(
                    s,
                    spell,
                    event,
                    crate::engine::asker::Asker::of(ctx),
                )
            })
        }
        Condition::Kicked => ctx.kicked > 0,
        Condition::KickedWith(i) => ctx.kicked & (1 << i) != 0,
        Condition::YourTurn => s.turn.active_player == player,
        // Rule 309.7.
        Condition::CompletedDungeon(which) => {
            crate::mechanics::dungeon::completed(s, player, which.as_ref()) > 0
        }
        Condition::YouHaveEnduringStory => s.player(player).enduring_story,
        Condition::YouHaveCitysBlessing => s.player(player).citys_blessing,
        Condition::DuringStep(step) => crate::lookups::step_now(s, |now| now == *step),
        Condition::IsMonarch(who) => s
            .monarch
            .is_some_and(|m| players(s, ctx, *who).contains(&m)),
        Condition::WasMonarchAsTurnBegan(who) => crate::mechanics::monarch::as_turn_began(s)
            .is_some_and(|m| players(s, ctx, *who).contains(&m)),
        Condition::SamePlayer(a, b) => {
            let (a, b) = (players(s, ctx, *a), players(s, ctx, *b));
            a.len() == 1 && a == b
        }
        Condition::AnchorWordChosen(i) => s
            .object(ctx.source)
            .is_some_and(|o| o.chosen_anchor == Some(*i)),
        // Rule 607.2d: the choice the linked "as this enters" ability made,
        // as the source last existed.
        Condition::ChosenTypeIs(t) => s
            .last_known_object(ctx.source)
            .is_some_and(|o| o.chosen_creature_type.as_deref() == Some(t.as_str())),
        Condition::ChosenColorIs(c) => {
            crate::engine::resolve::effects::chosen_color(s, ctx) == Some(*c)
        }
        // Rule 607.2d: the source as it is (or last existed).
        Condition::ColorChosen => s
            .last_known_object(ctx.source)
            .is_some_and(|o| o.chosen_color.is_some()),
        Condition::NumberChosen => s
            .last_known_object(ctx.source)
            .is_some_and(|o| o.chosen_number.is_some()),
        Condition::XIs(n) => ctx.x as i32 == amount(s, ctx, n),
        Condition::All(all) => all.iter().all(|c| condition_holds_with(s, c, ctx)),
        Condition::Any(any) => any.iter().any(|c| condition_holds_with(s, c, ctx)),
        // Rules 603.4 / 113.7a: how it was cast is a fact about the object,
        // read as it last existed if it left ("if you cast it" of a
        // creature bounced in response still holds).
        Condition::CastFromGraveyard => s
            .last_known_object(ctx.source)
            .is_some_and(|o| o.cast_from_graveyard),
        Condition::CastByItsPermission => s
            .last_known_object(ctx.source)
            .is_some_and(|o| o.cast_by_its_permission),
        Condition::DuringCombat { before_blockers } => {
            use crate::turn::Step;
            crate::lookups::step_now(s, |now| match now {
                Step::BeginningOfCombat | Step::DeclareAttackers => true,
                Step::DeclareBlockers
                | Step::FirstStrikeCombatDamage
                | Step::CombatDamage
                | Step::EndOfCombat => !before_blockers,
                _ => false,
            })
        }
        Condition::WasCast => s.last_known_object(ctx.source).is_some_and(|o| o.cast),
        Condition::YouCastIt => cast_by_you(s, ctx).is_some(),
        Condition::CastWhenSorceryCouldnt => {
            crate::lookups::note_steps();
            s.last_known_object(ctx.source)
                .is_some_and(|o| o.cast_when_sorcery_couldnt)
        }
        // Rule 601.2i: judged as it became cast, not now, for its caster.
        // While the card is still being cast (not yet on the stack: "choose
        // one. If [condition] as you cast this spell, choose both instead",
        // 700.2d), "as you cast" is now.
        Condition::WhenCast(c) => match s.last_known_object(ctx.source) {
            Some(o)
                if matches!(
                    o.zone,
                    Zone::Hand(_) | Zone::Library(_) | Zone::Graveyard(_) | Zone::Exile
                ) =>
            {
                condition_holds_with(s, c, ctx)
            }
            _ => cast_by_you(s, ctx).is_some_and(|o| o.held_as_cast.contains(c)),
        },
        Condition::CastFromHand => cast_by_you(s, ctx).is_some_and(|o| o.cast_from_hand),
        Condition::CastUsingTeamwork => s
            .last_known_object(ctx.source)
            .is_some_and(|o| o.costs_paid.teamwork),
        Condition::GiftPromised => s
            .last_known_object(ctx.source)
            .is_some_and(|o| o.costs_paid.gift.is_some()),
        Condition::OffspringPaid(i) => s
            .last_known_object(ctx.source)
            .is_some_and(|o| o.costs_paid.offspring & (1 << i) != 0),
        Condition::AdditionalCostPaid => s
            .last_known_object(ctx.source)
            .is_some_and(|o| o.costs_paid.optional_additional),
        Condition::CostOptionPaid(i) => s
            .last_known_object(ctx.source)
            .is_some_and(|o| o.costs_paid.option == Some(*i)),
        Condition::AlternativeCostPaid(alt) => s
            .last_known_object(ctx.source)
            .is_some_and(|o| o.alternative_cost_paid == Some(*alt)),
        // Rules 702.29a / 608.2: the instruction being followed is a
        // cycling ability's, of a source matching.
        // The source is the card discarded to pay the cost (702.29a): the
        // card it became (400.7), or as it last existed.
        Condition::ResolvingCyclingAbilityOf(filter) => s.resolving.as_ref().is_some_and(|r| {
            let card = s
                .objects
                .values()
                .find(|o| o.came_from(r.source))
                .map(|o| o.id)
                .unwrap_or(r.source);
            !r.spell
                && r.ability_index.is_some_and(|i| {
                    s.last_known_object(card).is_some_and(|o| {
                        matches!(
                            o.card.abilities.get(i),
                            Some(crate::ability::Ability::Cycling { .. })
                        )
                    })
                })
                && targets::matches_now_or_last_known(s, filter, card, Asker::of(ctx))
        }),
        Condition::ResolvingTriggeredAbilityOf(keyword) => s
            .resolving
            .as_ref()
            .is_some_and(|r| r.triggered_keyword == Some(*keyword)),
        // Rule 732.1.
        Condition::DayNight(when) => s.day_night == *when,
        Condition::YouSacrificedThisWay => ctx
            .last_sacrificed
            .and_then(|id| s.last_known_object(id))
            .is_some_and(|o| o.controller == ctx.controller),
        Condition::AmountAtLeast { amount: a, n } => amount(s, ctx, a) >= *n,
        Condition::AmountEquals { amount: a, n } => amount(s, ctx, a) == *n,
        // Rule 107.1: a whole number with exactly two divisors.
        Condition::AmountIsOdd(a) => amount(s, ctx, a) % 2 != 0,
        Condition::AmountIsPrime(a) => {
            let n = amount(s, ctx, a);
            n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
        }
        // Rule 608.2h: "if it was attacking" uses last known information.
        Condition::Matches { what, filter } => {
            let first =
                first_object(ctx, what).or_else(|| object_ids(s, ctx, what).first().copied());
            first.is_some_and(|id| {
                let by = Asker::of(ctx).as_player(player);
                // "If it's a Zombie card" of a card chosen in a graveyard.
                let card = match (what, filter.zone) {
                    (Objects::Target(_) | Objects::EachTarget, crate::target::FilterZone::Any) => {
                        card_it_is(s, ctx, what, id)
                    }
                    _ => None,
                };
                match card {
                    Some(_) if s.object(id).is_some() => targets::object_matches(s, filter, id, by),
                    Some(was) => targets::matches_as_it_was(s, filter, id, was, by),
                    None => targets::matches_now_or_last_known(s, filter, id, by),
                }
            })
        }
        // Rules 608.2c / 115.9b.
        Condition::SpellOrAbilityMatches { what, filter } => {
            let first =
                first_object(ctx, what).or_else(|| object_ids(s, ctx, what).first().copied());
            first.is_some_and(|id| {
                targets::on_stack_as_described(s, filter, id, Asker::of(ctx).as_player(player))
            })
        }
        // Rule 400.7: only the object it is, where it is now.
        Condition::ThisIsIn(zones) => s
            .object(ctx.source)
            .is_some_and(|o| zones.iter().any(|z| targets::zone_ok(*z, o.zone))),
        Condition::Not(inner) => !condition_holds_with(s, inner, ctx),
        // Rules 608.1 / 115.1: off the stack while it resolves, it still
        // targets what it targeted.
        Condition::ResolvingTargets(filter) => s.resolving.as_ref().is_some_and(|r| {
            r.targets.iter().any(|t| {
                matches!(t, Target::Object(id) if targets::object_matches(
                    s,
                    filter,
                    *id,
                    Asker::of(ctx).as_player(player),
                ))
            })
        }),
        Condition::DuringCombatAfterBlockers => {
            use crate::turn::Step;
            s.turn.blockers_declared
                && crate::lookups::step_now(s, |now| {
                    matches!(
                        now,
                        Step::DeclareBlockers
                            | Step::FirstStrikeCombatDamage
                            | Step::CombatDamage
                            | Step::EndOfCombat
                    )
                })
        }
        Condition::AfterUpkeep => s.turn.upkeep_ended,
        Condition::ForAnyPlayer {
            players: who,
            condition,
        } => players(s, ctx, *who).into_iter().any(|p| {
            let mut bound = ctx.clone();
            bound.that_player = Some(p);
            condition_holds_with(s, condition, &bound)
        }),
        Condition::PermissionUnusedThisTurn => s
            .object(ctx.source)
            .is_some_and(|o| !o.permission_used_this_turn),
        // Rules 506.8d-e: a combat phase that ended this turn was the first;
        // in it, the steps before combat damage (a declare attackers step
        // without attackers is followed by the end of combat step).
        Condition::BeforeCombatDamageStep => {
            use crate::turn::Step;
            crate::lookups::step_now(s, |now| {
                matches!(
                    now,
                    Step::Untap
                        | Step::Upkeep
                        | Step::Draw
                        | Step::PrecombatMain
                        | Step::BeginningOfCombat
                        | Step::DeclareAttackers
                        | Step::DeclareBlockers
                )
            }) && !s
                .history
                .this_turn
                .any(crate::event::EventKind::StepBegan, |e| {
                    matches!(
                        e,
                        crate::event::GameEvent::StepBegan {
                            step: Step::EndOfCombat,
                            ..
                        }
                    )
                })
        }
        Condition::BeforeAttackersDeclared => {
            use crate::turn::Step;
            !s.turn.declare_attackers_began
                && crate::lookups::step_now(s, |now| {
                    matches!(
                        now,
                        Step::Untap
                            | Step::Upkeep
                            | Step::Draw
                            | Step::PrecombatMain
                            | Step::BeginningOfCombat
                    )
                })
        }
    }
}

/// Rule 115.3: the objects `Objects::TargetsOfInstance` denotes.
fn targets_of_instance<'a>(
    ctx: &'a ResolutionContext,
    what: &Objects,
) -> impl Iterator<Item = ObjectId> + 'a {
    let wanted = match what {
        Objects::TargetsOfInstance(i) => Some(*i),
        _ => None,
    };
    let its = ctx.target_instances.iter().skip(ctx.target_window_start);
    ctx.chosen_targets()
        .iter()
        .zip(its)
        .filter(move |(_, instance)| Some(**instance) == wanted)
        .filter_map(|(target, _)| match target {
            Some(Target::Object(id)) => Some(*id),
            _ => None,
        })
}

/// The first object a reference denotes, without consulting the game (for
/// "this" and targets, which may have left the battlefield).
pub(super) fn first_object(ctx: &ResolutionContext, what: &Objects) -> Option<ObjectId> {
    match what {
        Objects::This => Some(ctx.source),
        Objects::Target(i) => ctx.object_target(*i),
        Objects::TargetsOfInstance(_) => targets_of_instance(ctx, what).next(),
        Objects::EachTarget => ctx.chosen_targets().iter().flatten().find_map(|t| match t {
            Target::Object(id) => Some(*id),
            _ => None,
        }),
        Objects::LastSacrificed => ctx.last_sacrificed,
        Objects::LastMoved => ctx.last_moved.first().copied(),
        Objects::MostVoted => crate::mechanics::vote::voted_for(&ctx.votes, true)
            .first()
            .copied(),
        Objects::VotedFor => crate::mechanics::vote::voted_for(&ctx.votes, false)
            .first()
            .copied(),
        Objects::LastChosen => ctx.last_chosen.first().copied(),
        Objects::Called(name) => ctx.known(*name).and_then(|o| o.objects.first().copied()),
        Objects::Tracked => ctx.tracked.first().copied(),
        Objects::LastTapped => ctx.last_tapped.first().copied(),
        Objects::DamageSource => ctx.damage_source,
        Objects::Triggering => ctx.triggering_object(),
        Objects::TriggeringOther => ctx.that(That::TriggeringOther),

        Objects::Affected => ctx.affected,
        Objects::PaidForCost => ctx.paid_for_cost.first().copied(),
        Objects::PermanentsPaidForCost | Objects::ConvokedThis => None,
        Objects::Attached
        | Objects::Matching(_)
        | Objects::InEvents { .. }
        | Objects::OnStack { .. }
        | Objects::ReturnedForCost
        | Objects::DiscardedForCost
        | Objects::SacrificedForCost
        | Objects::ChosenForCost
        | Objects::ExiledForCost
        | Objects::CastThisWay
        | Objects::CounteredAbilitySources
        | Objects::LinkedToThis
        | Objects::ExiledWithThis
        | Objects::TopOfLibrary { .. }
        | Objects::BottomOfLibrary { .. } => None,
        Objects::TargetAsChosen(i) => ctx.object_target(*i).or_else(|| {
            match ctx.chosen_targets.get(ctx.target_window_start + *i) {
                Some(Target::Object(id)) => Some(*id),
                _ => None,
            }
        }),
        Objects::TargetsOf(_) => None,
        Objects::CopiedBy(tokens) => ctx.copied_by(first_object(ctx, tokens)?),
    }
}

/// Rules 113.8 / 608.2h: the controller of an object, or of an ability on
/// the stack or countered, as it is now or last existed.
fn controller_of(s: &GameState, ctx: &ResolutionContext, id: ObjectId) -> Option<PlayerId> {
    s.last_known_object(id).map(|o| o.controller).or_else(|| {
        s.abilities_on_stack()
            .chain(ctx.countered.iter())
            .find(|e| e.ability_id == Some(id))
            .map(|e| e.controller)
    })
}

pub(crate) fn players(s: &GameState, ctx: &ResolutionContext, who: PlayerRef) -> Vec<PlayerId> {
    match who {
        PlayerRef::Controller => vec![ctx.controller],
        PlayerRef::Target(i) => ctx.player_target(i).into_iter().collect(),
        // "Its controller" after it left the battlefield: last known information.
        // Rules 113.8 / 608.2h: "its controller" of a targeted activated
        // or triggered ability is the controller of that ability on the
        // stack, as it last was there once countered.
        PlayerRef::ControllerOfTarget(i) => ctx
            .object_target(i)
            .and_then(|id| controller_of(s, ctx, id))
            .into_iter()
            .collect(),
        PlayerRef::ControllerOf(that) => ctx
            .that(that)
            .and_then(|id| controller_of(s, ctx, id))
            .into_iter()
            .collect(),
        PlayerRef::OwnerOf(that) => ctx
            .that(that)
            .and_then(|id| s.last_known_object(id))
            .map(|o| o.owner)
            .into_iter()
            .collect(),
        PlayerRef::Triggering => ctx.triggering_player().into_iter().collect(),
        PlayerRef::EachOtherThanTriggering => {
            let other = ctx.triggering_player();
            s.apnap_order()
                .into_iter()
                .filter(|p| Some(*p) != other)
                .collect()
        }
        PlayerRef::TargetOrItsController(i) => match ctx.player_target(i) {
            Some(p) => vec![p],
            None => players(s, ctx, PlayerRef::ControllerOfTarget(i)),
        },
        PlayerRef::OwnerOfTarget(i) => ctx
            .object_target(i)
            .and_then(|id| s.last_known_object(id))
            .map(|o| vec![o.owner])
            .unwrap_or_default(),
        // Rule 108.3: the source's owner, whoever controls it.
        PlayerRef::OwnerOfThis => s
            .last_known_object(ctx.source)
            .map(|o| vec![o.owner])
            .unwrap_or_default(),
        // Rule 101.4: players act in APNAP order (so do their draws,
        // 121.2c).
        PlayerRef::EachOpponent => s
            .apnap_order()
            .into_iter()
            .filter(|p| *p != ctx.controller)
            .collect(),
        PlayerRef::EachPlayer => s.apnap_order(),
        // Rule 102.1: the player whose turn it is.
        PlayerRef::ActivePlayer => vec![s.turn.active_player],
        PlayerRef::Monarch => s.monarch.into_iter().collect(),
        PlayerRef::WithInitiative => s.initiative.into_iter().collect(),
        PlayerRef::OpponentsVoting { for_yours } => crate::mechanics::vote::opponents_voting(
            &ctx.votes,
            ctx.controller,
            players(s, ctx, PlayerRef::EachOpponent),
            for_yours,
        ),
        PlayerRef::EachOtherThanTarget(i) => {
            let other = ctx.player_target(i);
            s.apnap_order()
                .into_iter()
                .filter(|p| Some(*p) != other)
                .collect()
        }
        PlayerRef::Specific(p) => vec![p],
        // Rule 101.4: in APNAP order.
        PlayerRef::CoinCameUpTails => s
            .apnap_order()
            .into_iter()
            .filter(|p| ctx.coin_tails.contains(p))
            .collect(),
        PlayerRef::EachWhoDoes => s
            .apnap_order()
            .into_iter()
            .filter(|p| ctx.who_do.contains(p))
            .collect(),
        PlayerRef::EachFriend | PlayerRef::EachFoe => {
            let chosen = if who == PlayerRef::EachFriend {
                &ctx.friends
            } else {
                &ctx.foes
            };
            s.apnap_order()
                .into_iter()
                .filter(|p| chosen.contains(p))
                .collect()
        }
        PlayerRef::ThatPlayer => ctx.that_player.into_iter().collect(),
        // Rules 607.2 / 608.2h.
        PlayerRef::LastTargeted => s
            .last_known_object(ctx.source)
            .and_then(|o| o.last_targeted)
            .into_iter()
            .collect(),
        // Rule 101.4: in APNAP order.
        PlayerRef::EachOtherThanThatPlayer => s
            .apnap_order()
            .into_iter()
            .filter(|p| Some(*p) != ctx.that_player)
            .collect(),
        PlayerRef::DefendingPlayer => defending_player_of_source(s, ctx.source)
            .into_iter()
            .collect(),
        // Rule 702.174a: the opponent the gift was promised to.
        PlayerRef::GiftRecipient => s
            .last_known_object(ctx.source)
            .and_then(|o| o.costs_paid.gift)
            .into_iter()
            .collect(),
        // Rule 101.4: the target players, in APNAP order.
        // Rule 101.1: turn order from the controller, as the card says.
        PlayerRef::EachPlayerStartingWithYou => {
            let mut order = s.apnap_order();
            if let Some(at) = order.iter().position(|p| *p == ctx.controller) {
                order.rotate_left(at);
            }
            order
        }
        PlayerRef::EachTargetPlayer => s
            .apnap_order()
            .into_iter()
            .filter(|p| ctx.targets.contains(&Some(Target::Player(*p))))
            .collect(),
        // Rules 303.4 / 301.5: the controller of what the source is
        // attached to (608.2h: as it last existed if either has left).
        // Rule 607.2d: the player chosen as the source entered.
        // Rule 608.2h: the controller of the object the amount is for.
        PlayerRef::ItsController => ctx
            .affected
            .and_then(|id| s.last_known_object(id))
            .map(|o| o.controller)
            .into_iter()
            .collect(),
        // Rules 605.3a / 106.4: the player chosen as a mana ability
        // resolves (its controller when none was named).
        PlayerRef::ChosenForManaAbility => vec![ctx.mana_player.unwrap_or(ctx.controller)],
        PlayerRef::ChosenPlayer => s
            .last_known_object(ctx.source)
            .and_then(|o| o.chosen_player)
            .into_iter()
            .collect(),
        PlayerRef::ControllerOfAttached => s
            .last_known_object(ctx.source)
            .and_then(|o| o.attached_to)
            .and_then(|id| s.last_known_object(id))
            .map(|o| vec![o.controller])
            .unwrap_or_default(),
        // Rule 108.3: the owner of the permanent the source is attached to.
        PlayerRef::OwnerOfAttached => s
            .last_known_object(ctx.source)
            .and_then(|o| o.attached_to)
            .and_then(|id| s.last_known_object(id))
            .map(|o| vec![o.owner])
            .unwrap_or_default(),
        // Rule 702.5d: the player the source Aura enchants.
        PlayerRef::EnchantedPlayer => s
            .last_known_object(ctx.source)
            .and_then(|o| o.attached_to_player)
            .into_iter()
            .collect(),
        // Rule 201.5a: the controller of the object whose effect granted
        // the resolving ability (as it last existed, 608.2h); of the source
        // itself when the ability wasn't granted.
        PlayerRef::ControllerOfGranter => s
            .last_known_object(ctx.granted_by.unwrap_or(ctx.source))
            .map(|o| vec![o.controller])
            .unwrap_or_default(),
        // Rules 201.5a / 601.2a: who cast that object.
        PlayerRef::CasterOfGranter => s
            .last_known_object(ctx.granted_by.unwrap_or(ctx.source))
            .and_then(|o| o.cast_by)
            .into_iter()
            .collect(),
    }
}

/// Rule 508.5: the defending player an ability refers to: the one its
/// source is attacking, or, for an Aura or Equipment ("whenever enchanted /
/// equipped creature attacks, defending player ..."), the one the creature
/// it's attached to is attacking (the ability refers to that creature).
pub(crate) fn defending_player_of_source(s: &GameState, source: ObjectId) -> Option<PlayerId> {
    defending_player(s, source)
        .or_else(|| {
            s.last_known_object(source)
                .and_then(|o| o.attached_to)
                .and_then(|creature| defending_player(s, creature))
        })
        .or_else(|| {
            // Rule 506.2: a source that isn't attacking (nor attached to an
            // attacker) — "whenever a creature you control attacks, tap
            // target creature defending player controls" — names the player
            // being attacked, when there is only one (a two-player game).
            let defending = crate::engine::combat::defending_players(s);
            (defending.len() == 1).then(|| defending[0])
        })
        .or_else(|| {
            // Rule 508.5: the attacking creature is gone, and what it left
            // behind (an Equipment) no longer says which it was: the player
            // the last attackers declared this turn were attacking.
            let attacks = crate::event::EventKind::Attacked;
            s.history.this_turn.find_last(attacks, |e| match e {
                crate::event::GameEvent::Attacked { defenders, .. } => {
                    let first = *defenders.first()?;
                    Some(first).filter(|p| defenders.iter().all(|d| d == p))
                }
                _ => None,
            })
        })
}

/// Rule 508.5: the defending player an attacking creature's ability refers
/// to: the player it's attacking or the controller of the planeswalker it's
/// attacking, or, once it's no longer attacking, the one it was attacking
/// before it left combat (from last known information, or, still on the
/// battlefield, as it was declared).
pub(crate) fn defending_player(s: &GameState, creature: ObjectId) -> Option<PlayerId> {
    let now = s.object(creature).and_then(|o| o.attacking);
    let before = s.last_known.get(&creature).and_then(|o| o.attacking);
    now.or(before)
        .and_then(|t| crate::engine::combat::attack_target_controller(s, t))
        .or_else(|| {
            let attacks = crate::event::EventKind::Attacked;
            s.history.this_turn.find_last(attacks, |e| match e {
                crate::event::GameEvent::Attacked {
                    attackers,
                    defenders,
                    ..
                } => {
                    let i = attackers.iter().position(|a| *a == creature)?;
                    defenders.get(i).copied()
                }
                _ => None,
            })
        })
}

/// Rules 400.7 / 608.2h: `id`, one of `of`, as a card rather than the
/// permanent it was: a target chosen in a graveyard is that card, not the
/// permanent it was before it died this turn: as it is there, or as it last
/// existed there once it has left. A card that left a graveyard or exile
/// after dying this turn is judged as it was there; "this" and the object of
/// the triggering event still look back at the permanent it was (603.10a).
fn card_it_is<'a>(
    s: &'a GameState,
    ctx: &ResolutionContext,
    of: &Objects,
    id: ObjectId,
) -> Option<&'a GameObject> {
    let there = || {
        s.object(id)
            .filter(|o| !o.is_on_battlefield())
            .or_else(|| s.last_known_off_battlefield(id))
    };
    match of {
        Objects::Target(i) if *i < ctx.chosen_targets().len() => s.as_graveyard_card(id),
        Objects::EachTarget => s.as_graveyard_card(id),
        Objects::This | Objects::Target(_) | Objects::Triggering | Objects::TriggeringOther => None,
        // A permanent an instruction moved ("sacrifice a creature. When you
        // do, ... that creature's power"): as it last existed on the
        // battlefield, wherever its card went since.
        Objects::LastMoved | Objects::LastSacrificed => None,
        // Likewise one sacrificed, exiled or returned to pay a cost ("the
        // sacrificed creature's toughness").
        Objects::PaidForCost | Objects::PermanentsPaidForCost => None,
        Objects::Called(n) if ctx.known(*n).is_some_and(|o| o.moved) => None,
        // Rule 400.7: "the exiled card", "a card exiled with this": the card
        // there, not the permanent it was before ("the exiled card's power"
        // counts no counter that permanent had).
        Objects::ExiledWithThis
        | Objects::LinkedToThis
        | Objects::TopOfLibrary { .. }
        | Objects::BottomOfLibrary { .. } => there(),
        Objects::Matching(filter) if filter.zone != crate::target::FilterZone::Any => there(),
        _ => s.last_known_off_battlefield(id),
    }
}

/// Whether `of` describes what is there now, rather than naming particular
/// objects (which may have left since, 608.2h).
fn found_now(of: &Objects) -> bool {
    matches!(
        of,
        Objects::Matching(_)
            | Objects::InEvents { .. }
            | Objects::ExiledWithThis
            | Objects::LinkedToThis
            | Objects::TopOfLibrary { .. }
            | Objects::BottomOfLibrary { .. }
    )
}

/// Rule 608.2h: `id`, one of `of`, and the characteristics an amount reads:
/// as it is now, or as it last existed.
fn judged_as<'a>(
    s: &'a GameState,
    ctx: &ResolutionContext,
    of: &Objects,
    id: ObjectId,
) -> Option<(&'a GameObject, std::sync::Arc<crate::card::CardDefinition>)> {
    let o = card_it_is(s, ctx, of, id).or_else(|| s.last_known_object(id))?;
    // Rules 613 / 202.3 / 708.2: an object that exists now is judged by its
    // characteristics, with continuous effects applied (a face-down spell or
    // permanent has no colors and no mana cost); last known information
    // already holds them as they last were.
    let chars = match s.object(id) {
        Some(live) if std::ptr::eq(live, o) => {
            s.characteristics_arc(id).unwrap_or_else(|| o.card.clone())
        }
        _ => o.card.clone(),
    };
    Some((o, chars))
}

/// Rule 608.2h: `what` about the object `id`, one of `of`.
fn quantity(
    s: &GameState,
    ctx: &ResolutionContext,
    of: &Objects,
    id: ObjectId,
    what: &Quantity,
) -> i32 {
    let card = card_it_is(s, ctx, of, id);
    let Some((o, chars)) = judged_as(s, ctx, of, id) else {
        return 0;
    };
    let there_now = card.is_some() && s.object(id).is_some();
    match what {
        Quantity::Power if there_now => s.power(id).unwrap_or(0),
        Quantity::Toughness if there_now => s.toughness(id).unwrap_or(0),
        Quantity::BasePower if there_now => s.base_power(id).unwrap_or(0),
        Quantity::BaseToughness if there_now => s.base_toughness(id).unwrap_or(0),
        Quantity::Power | Quantity::BasePower if card.is_some() => o.card.power.unwrap_or(0),
        Quantity::Toughness | Quantity::BaseToughness if card.is_some() => {
            o.card.toughness.unwrap_or(0)
        }
        Quantity::Power => s.last_known_power(id).unwrap_or(0),
        // Rule 208.4b.
        Quantity::BasePower => s.last_known_base_power(id).unwrap_or(0),
        Quantity::BaseToughness => s.last_known_base_toughness(id).unwrap_or(0),
        Quantity::Toughness => s.last_known_toughness(id).unwrap_or(0),
        Quantity::ManaValue => o.mana_value_as(&chars) as i32,
        // Rule 400.7: the card a permanent that entered as a copy is.
        Quantity::CardManaValue => o.original_card.as_ref().unwrap_or(&o.card).mana_value() as i32,
        Quantity::ColorCount => chars.colors.len() as i32,
        Quantity::Counters(kind) => o.counter(kind) as i32,
        // Rules 107.4 / 107.4e-f: the symbols of that color.
        Quantity::ManaSymbols(color) => chars.mana_cost.as_ref().map_or(0, |c| {
            c.symbols.iter().filter(|m| m.is_of_color(*color)).count() as i32
        }),
        // Rules 107.4 / 202.1: each colored symbol once.
        Quantity::ColoredManaSymbols => chars.mana_cost.as_ref().map_or(0, |c| {
            c.symbols
                .iter()
                .filter(|m| crate::mana::Color::ALL.iter().any(|k| m.is_of_color(*k)))
                .count() as i32
        }),
        // Rule 122.1: every kind together.
        Quantity::TotalCounters => o.counters.values().sum::<u32>() as i32,
        // Rules 603.10a / 608.2h: what was attached to it as it
        // left the battlefield, each as it was then.
        // Still on the battlefield: what's attached to it now.
        Quantity::AttachedWhenItLeft(filter)
            if s.object(o.id).is_some_and(|now| now.is_on_battlefield()) =>
        {
            s.permanents()
                .filter(|a| a.attached_to == Some(o.id))
                .filter(|a| crate::engine::targets::object_matches(s, filter, a.id, Asker::of(ctx)))
                .count() as i32
        }
        Quantity::AttachedWhenItLeft(filter) => {
            crate::engine::targets::attached_as_it_left(s, o, filter, Asker::of(ctx)).count() as i32
        }
        // Rule 702.82b: what it devoured, each as it last existed.
        Quantity::Devoured(filter) => o
            .devoured
            .iter()
            .filter(|a| {
                crate::engine::targets::matches_last_known(
                    s,
                    filter,
                    &a.card,
                    a.controller,
                    a.token,
                    ObjectId(u32::MAX),
                    Asker::of(ctx),
                )
            })
            .count() as i32,
        // Rule 702.122c: each creature that crewed it once, gone or
        // not.
        Quantity::CreaturesThatCrewedIt => {
            let mut crew = o.crewed_by.clone();
            crew.sort_unstable();
            crew.dedup();
            crew.len() as i32
        }
        // Rule 702.51c: each creature that convoked it, gone or not.
        Quantity::CreaturesThatConvokedIt => o.costs_paid.convoked.len() as i32,
        // Rule 601.2h: the mana that paid its total cost.
        Quantity::ManaSpentToCast => o.mana_spent_to_cast.len() as i32,
        // Rule 107.4h: the mana from snow sources among it.
        Quantity::SnowManaSpentToCast => o.mana_spent_snow.len() as i32,
        // Rules 107.4h / 105.1: of its colors.
        Quantity::SnowManaOfItsColorsSpentToCast => {
            let colors = s
                .characteristics_arc(o.id)
                .map(|c| c.colors.clone())
                .unwrap_or_else(|| o.card.colors.clone());
            o.mana_spent_snow
                .iter()
                .filter(|m| m.color().is_some_and(|c| colors.contains(&c)))
                .count() as i32
        }
        // Rules 105.1 / 105.2c: the colors among that mana.
        Quantity::ColorsOfManaSpentToCast => mana_spent_measure(
            s,
            ctx,
            &crate::effect::ManaSpent::Colors,
            &o.mana_spent_to_cast,
            &o.mana_spent_sources,
        ),
        // Rule 601.2h: the mana of that type among what paid it.
        Quantity::ManaOfTypeSpentToCast(kind) => mana_spent_measure(
            s,
            ctx,
            &crate::effect::ManaSpent::OfType(*kind),
            &o.mana_spent_to_cast,
            &o.mana_spent_sources,
        ),
        // Rules 107.3 / 601.2h: the mana of that type spent on X.
        Quantity::ManaOfTypeSpentOnX(kind) => {
            o.mana_spent_on_x.iter().filter(|m| *m == kind).count() as i32
        }
        // Rules 601.2h / 106.3: the mana among it from sources of a
        // kind, each source as it was when the mana was spent.
        Quantity::ManaFromSourcesSpentToCast(filter) => mana_spent_measure(
            s,
            ctx,
            &crate::effect::ManaSpent::FromSources(filter.clone()),
            &o.mana_spent_to_cast,
            &o.mana_spent_sources,
        ),
        // Rule 107.3: the X chosen as it was cast.
        Quantity::ValueOfX => o.x as i32,
        // Rule 700.2d: the modes chosen as it was cast (601.2b).
        Quantity::ModesChosen => {
            s.stack
                .iter()
                .find(|e| matches!(e.source, crate::stack::StackSource::Spell(x) if x == id))
                .map_or(0, |e| e.modes.len() + usize::from(e.mode.is_some())) as i32
        }
        // Rules 717.2b / 717.2d: level 1 without a level.
        Quantity::Level => o.class_level.unwrap_or(1) as i32,
        // Rule 205.3m: its creature types now (as it last existed
        // once it has left the battlefield).
        Quantity::CreatureTypes => {
            let card = s.characteristics_arc(id).unwrap_or_else(|| o.card.clone());
            creature_types(&card).len() as i32
        }
        Quantity::SupertypesTypesAndSubtypes => {
            let card = s.characteristics_arc(id).unwrap_or_else(|| o.card.clone());
            (card.supertypes.len() + card.types.len() + card.subtypes.len()) as i32
        }
        Quantity::NotedCreatureTypes => o.noted_types.len() as i32,
        // Rule 706.8a.
        Quantity::MostStoredResultsAlike => crate::mechanics::dice::most_alike(&o.stored_results),
        // Rules 702.33d / 702.33f: the kicker costs paid for it.
        Quantity::TimesKicked => {
            (o.costs_paid.times_kicked).max(o.kickers_paid().count_ones()) as i32
        }
        // Rule 118.8: its additional cost paid any number of times.
        Quantity::TimesPaid(instance) => {
            o.costs_paid.repeatable.get(*instance).copied().unwrap_or(0) as i32
        }
        // Rule 702.164b: the N of each of its toxic abilities, now
        // (as it last existed once it has left the battlefield).
        Quantity::TotalToxicValue => {
            let card = s.characteristics_arc(id).unwrap_or_else(|| o.card.clone());
            card.total_toxic_value() as i32
        }
        // Rule 702.45a: the N of each of its bushido abilities, an X
        // for its controller with it as "this".
        Quantity::TotalBushido => {
            let card = s.characteristics_arc(id).unwrap_or_else(|| o.card.clone());
            card.abilities
                .iter()
                .filter_map(crate::mechanics::bushido::points)
                .map(|n| s.evaluate_amount(n, o.controller, Some(id)))
                .sum()
        }
        // Rule 702.140c.
        Quantity::TimesMutated => o.times_mutated() as i32,
        // Rule 404.2: the top card is the last put there. Where it is
        // now, not where it last was if it died this turn.
        Quantity::CardsAboveIt(filter) | Quantity::CardsBelowIt(filter) => {
            match s.object(id).map_or(o.zone, |now| now.zone) {
                crate::zone::Zone::Graveyard(p) => {
                    crate::lookups::note_graveyard_order();
                    let yard = &s.player(p).graveyard;
                    let place = yard.iter().position(|c| *c == id).unwrap_or(yard.len());
                    let cards = match what {
                        Quantity::CardsBelowIt(_) => &yard[..place],
                        _ => yard.get(place + 1..).unwrap_or_default(),
                    };
                    cards
                        .iter()
                        .filter(|c| targets::object_matches(s, filter, **c, Asker::of(ctx)))
                        .count() as i32
                }
                _ => 0,
            }
        }
        Quantity::CardsAboveItInLibrary => match s.object(id).map(|now| now.zone) {
            Some(crate::zone::Zone::Library(p)) => {
                let library = &s.player(p).library;
                library.iter().position(|c| *c == id).unwrap_or(0) as i32
            }
            _ => 0,
        },
        // Rules 702.184a / 702.184c: power, or toughness if a
        // static says so; rule 608.2h: a creature gone by now is
        // judged as it last existed on the battlefield, against the
        // statics applying now.
        Quantity::StationAmount => {
            let (by_toughness, times, bonus) =
                crate::mechanics::crew::tap_cost_changes(s, id, crate::ability::TapCost::Station);
            let base = if by_toughness {
                s.last_known_toughness(id).unwrap_or(0)
            } else {
                s.last_known_power(id).unwrap_or(0)
            };
            base.saturating_mul(times) + bonus
        }
        // Rule 702.40a: the spells cast this turn before it was.
        Quantity::SpellsCastBeforeItThisTurn => {
            let casts = crate::event::EventKind::SpellCast;
            let it = |e: &crate::event::GameEvent| matches!(e, crate::event::GameEvent::SpellCast { spell, .. } if *spell == id);
            let mut events = s.history.this_turn.of(casts);
            events.position(|(_, e)| it(e)).unwrap_or(0) as i32
        }
        Quantity::SpellsItsCasterCastBeforeItThisGame => {
            use crate::event::GameEvent::SpellCast;
            let casts = || s.history.this_turn.of(crate::event::EventKind::SpellCast);
            let Some((at, caster)) = casts().find_map(|(at, e)| match e {
                SpellCast { spell, caster, .. } if *spell == id => Some((at, *caster)),
                _ => None,
            }) else {
                return 0;
            };
            let from_it = casts()
                .filter(|(i, e)| {
                    *i >= at && matches!(e, SpellCast { caster: by, .. } if *by == caster)
                })
                .count();
            s.player(caster).spells_cast_this_game as i32 - from_it as i32
        }
    }
}

/// Rule 608.2h: information is determined once, when the effect is applied;
/// 107.3c: an X defined by the text ("where X is ...") is computed then, so
/// it may change while the spell or ability waits on the stack.
pub(crate) fn amount(s: &GameState, ctx: &ResolutionContext, value: &Amount) -> i32 {
    let _layers = s.layer_session();
    match value {
        Amount::Fixed(n) => *n,
        // An engine limit: 2^16 is more cards than any game has.
        Amount::TwoToThePowerOf(exponent) => 1 << amount(s, ctx, exponent).clamp(0, 16),
        // Rule 107.3e: the X in the cost is the value chosen for it.
        Amount::X => ctx.x as i32,
        Amount::EventAmount => ctx.event_amount,
        // Rules 615.5 / 615.12.
        Amount::PreventedThisWay => ctx.prevented,
        Amount::Quantity { of, what } => {
            // Rule 607.3: "the exiled card" is each card the linked ability
            // exiled, and what's asked about it the sum of the answers.
            if matches!(of, Objects::ExiledWithThis) {
                return object_ids(s, ctx, of)
                    .into_iter()
                    .map(|id| quantity(s, ctx, of, id, what))
                    .sum();
            }
            // Objects that left the battlefield, or a graveyard or exile
            // during the resolution, use last known information (608.2h);
            // "this" and targets are looked up without the game so
            // a card now in a graveyard still counts.
            let id = first_object(ctx, of).or_else(|| object_ids(s, ctx, of).first().copied());
            id.map_or(0, |id| quantity(s, ctx, of, id, what))
        }
        Amount::Aggregate { over, what } => {
            let ids = object_ids(s, ctx, over);
            if *what == Aggregate::Count {
                return ids.len() as i32;
            }
            // Rule 608.2h: what this resolution did or was paid with, each as
            // it is now or last existed; what matches a description, as it is.
            let judged: Vec<_> = if !found_now(over) {
                ids.iter()
                    .filter_map(|id| judged_as(s, ctx, over, *id))
                    .collect()
            } else {
                ids.iter()
                    .filter_map(|id| Some((s.object(*id)?, s.characteristics_arc(*id)?)))
                    .collect()
            };
            let chars = || judged.iter().map(|(_, c)| c);
            let mana_values = || judged.iter().map(|(o, c)| o.mana_value_as(c) as i32);
            // Rules 208.3 / 208.5: a creature's, 0 if it has no value.
            let creatures = || chars().filter(|c| c.is_creature());
            let powers = || creatures().map(|c| c.power.unwrap_or(0));
            let toughnesses = || creatures().map(|c| c.toughness.unwrap_or(0));
            match what {
                Aggregate::Count => ids.len() as i32,
                Aggregate::TotalPower => powers().sum(),
                // Rule 608.2h: as each last existed on the battlefield.
                Aggregate::TotalPowerAsLastExisted => {
                    ids.iter().filter_map(|id| s.last_known_power(*id)).sum()
                }
                Aggregate::TotalToughness => toughnesses().sum(),
                Aggregate::TotalManaValue => mana_values().sum(),
                // Rules 601.2h / 400.7d: each as it is now or last existed.
                Aggregate::TotalManaSpentToCast => ids
                    .iter()
                    .filter_map(|id| s.last_known_object(*id))
                    .map(|o| o.mana_spent_to_cast.len() as i32)
                    .sum(),
                Aggregate::GreatestPower => powers().max().unwrap_or(0),
                Aggregate::GreatestManaValue => mana_values().max().unwrap_or(0),
                Aggregate::DistinctColors => {
                    let mut colors: Vec<crate::mana::Color> =
                        chars().flat_map(|c| c.colors.clone()).collect();
                    colors.sort();
                    colors.dedup();
                    colors.len() as i32
                }
                Aggregate::DistinctSubtypes(card_type) => {
                    // Rules 205.3 / 205.3j: only that card type's subtypes;
                    // rules 205.3m / 702.73a: an object that is every
                    // creature type has each of them.
                    let mut subtypes: Vec<String> = chars()
                        .flat_map(|c| {
                            if *card_type == crate::card::CardType::Creature {
                                creature_types(c)
                                    .into_iter()
                                    .map(str::to_string)
                                    .collect::<Vec<_>>()
                            } else {
                                c.subtypes
                                    .iter()
                                    .filter(|t| crate::subtypes::corresponds_to(t, &[*card_type]))
                                    .cloned()
                                    .collect()
                            }
                        })
                        .collect();
                    subtypes.sort();
                    subtypes.dedup();
                    subtypes.len() as i32
                }
                Aggregate::KeywordsAmong(keywords) => keywords
                    .iter()
                    .filter(|k| chars().any(|c| c.found_with_keyword(**k)))
                    .count() as i32,
                Aggregate::PartySize => {
                    let masks: Vec<u8> = chars()
                        .filter(|c| c.is_creature())
                        .map(|c| crate::mechanics::party::party_slots(c))
                        .collect();
                    crate::mechanics::party::party_size(&masks)
                }
                Aggregate::GreatestToughness => toughnesses().max().unwrap_or(0),
                // Rule 202.3.
                Aggregate::LeastManaValue => mana_values().min().unwrap_or(0),
                // Rule 208.1.
                Aggregate::LeastPower => powers().min().unwrap_or(0),
                // Rule 701.39a.
                Aggregate::LeastToughness => toughnesses().min().unwrap_or(0),
                Aggregate::DistinctPowers => {
                    let mut powers: Vec<i32> = powers().collect();
                    powers.sort_unstable();
                    powers.dedup();
                    powers.len() as i32
                }
                // Rule 305.6: the basic land types among their subtypes.
                Aggregate::BasicLandTypes => {
                    let mut types: Vec<String> = chars()
                        .flat_map(|c| c.subtypes.clone())
                        .filter(|t| {
                            ["Plains", "Island", "Swamp", "Mountain", "Forest"]
                                .contains(&t.as_str())
                        })
                        .collect();
                    types.sort();
                    types.dedup();
                    types.len() as i32
                }
                // Rule 105.1: for each color, how many of them have it.
                Aggregate::GreatestNumberSharingAColor => {
                    let colors: Vec<Vec<crate::mana::Color>> =
                        chars().map(|c| c.colors.clone()).collect();
                    crate::mana::Color::ALL
                        .iter()
                        .map(|c| colors.iter().filter(|of| of.contains(c)).count() as i32)
                        .max()
                        .unwrap_or(0)
                }
                // Rule 205.2a: for each card type, how many of them have it.
                Aggregate::GreatestNumberSharingACardType => {
                    let types: Vec<Vec<crate::card::CardType>> =
                        chars().map(|c| c.types.clone()).collect();
                    crate::card::CardType::ALL
                        .iter()
                        .map(|t| types.iter().filter(|of| of.contains(t)).count() as i32)
                        .max()
                        .unwrap_or(0)
                }
                // Rule 205.2a: for each combination of card types, how many of
                // them have exactly it.
                Aggregate::GreatestNumberSharingAllCardTypes => {
                    let types: Vec<std::collections::BTreeSet<crate::card::CardType>> = ids
                        .iter()
                        .filter_map(|id| s.characteristics_arc(*id))
                        .map(|c| c.types.iter().copied().collect())
                        .filter(|of: &std::collections::BTreeSet<_>| !of.is_empty())
                        .collect();
                    types
                        .iter()
                        .map(|t| types.iter().filter(|of| *of == t).count() as i32)
                        .max()
                        .unwrap_or(0)
                }
                // Rule 201.2a: for each name, how many of them have it.
                Aggregate::GreatestNumberSharingAName => {
                    let cards: Vec<&std::sync::Arc<crate::card::CardDefinition>> =
                        chars().collect();
                    cards
                        .iter()
                        .flat_map(|c| c.names())
                        .map(|n| cards.iter().filter(|c| c.has_name(n)).count() as i32)
                        .max()
                        .unwrap_or(0)
                        // Those with every name of a kind share them all.
                        .max(
                            cards
                                .iter()
                                .filter(|c| c.all_nonlegendary_creature_names)
                                .count() as i32,
                        )
                }
                // Rule 202.1: mana costs, symbol by symbol; 709.4b: a split
                // card's halves' costs combined, their generic mana one
                // symbol.
                Aggregate::DistinctManaCosts => {
                    let mut costs: Vec<Vec<crate::mana::ManaSymbol>> = chars()
                        .filter_map(|c| c.mana_cost.as_ref().map(|m| m.symbols.clone()))
                        .map(|mut symbols| {
                            use crate::mana::ManaSymbol::Generic;
                            let generic = |m: &crate::mana::ManaSymbol| match m {
                                Generic(n) => Some(*n),
                                _ => None,
                            };
                            let numbers = symbols.iter().filter_map(generic);
                            if numbers.clone().count() > 1 {
                                let total = numbers.sum();
                                symbols.retain(|m| generic(m).is_none());
                                symbols.push(Generic(total));
                            }
                            symbols.sort_by_key(|m| format!("{m:?}"));
                            symbols
                        })
                        .collect();
                    costs.sort_by_key(|c| format!("{c:?}"));
                    costs.dedup();
                    costs.len() as i32
                }
                Aggregate::DistinctManaValues => {
                    let mut values: Vec<i32> = mana_values().collect();
                    values.sort_unstable();
                    values.dedup();
                    values.len() as i32
                }
                // Rule 205.2a: the card types; an artifact creature counts both.
                // Rule 110.4: the six permanent types only.
                Aggregate::DistinctPermanentTypes => {
                    let mut types: Vec<crate::card::CardType> = chars()
                        .flat_map(|c| c.types.clone())
                        .filter(|t| t.is_permanent_type())
                        .collect();
                    types.sort();
                    types.dedup();
                    types.len() as i32
                }
                // Rule 608.2h: one that's gone (a permanent sacrificed for the
                // cost) as it last existed.
                Aggregate::DistinctCardTypes => {
                    let mut types: Vec<crate::card::CardType> =
                        chars().flat_map(|c| c.types.clone()).collect();
                    types.sort();
                    types.dedup();
                    types.len() as i32
                }
                // Rule 105.5: a color pair is exactly two of the five colors.
                Aggregate::DistinctColorPairs => {
                    let mut pairs: Vec<Vec<crate::mana::Color>> = chars()
                        .map(|c| {
                            let mut colors = c.colors.clone();
                            colors.sort();
                            colors.dedup();
                            colors
                        })
                        .filter(|colors| colors.len() == 2)
                        .collect();
                    pairs.sort();
                    pairs.dedup();
                    pairs.len() as i32
                }
                // Rule 122.1: each kind of counter once, however many of
                // it there are. Rule 608.2h: one that has left, as it last existed.
                Aggregate::DistinctCounterKinds => {
                    let mut kinds: Vec<&crate::object::CounterKind> = judged
                        .iter()
                        .map(|(o, _)| o)
                        .flat_map(|o| o.counters.iter().filter(|(_, n)| **n > 0).map(|(k, _)| k))
                        .collect();
                    kinds.sort();
                    kinds.dedup();
                    kinds.len() as i32
                }
                // Rule 122.1: every kind together.
                Aggregate::TotalCountersOfAllKinds => judged
                    .iter()
                    .map(|(o, _)| o)
                    .map(|o| o.counters.values().sum::<u32>() as i32)
                    .sum(),
                Aggregate::TotalCounters(kind) => judged
                    .iter()
                    .map(|(o, _)| o)
                    .map(|o| o.counter(kind) as i32)
                    .sum(),
                // Rules 107.4 / 107.4e-f / 202.1: each symbol of that color.
                Aggregate::ManaSymbols(color) => chars()
                    .map(|c| {
                        c.mana_cost.as_ref().map_or(0, |m| {
                            m.symbols.iter().filter(|x| x.is_of_color(*color)).count() as i32
                        })
                    })
                    .sum(),
                // Rule 205.3m: for each creature type, how many of them have
                // it (one that is every creature type has each).
                Aggregate::GreatestNumberSharingACreatureType => {
                    let types: Vec<Vec<&'static str>> =
                        chars().map(|c| creature_types(c)).collect();
                    crate::subtypes::CREATURE_TYPES
                        .iter()
                        .map(|t| types.iter().filter(|of| of.contains(t)).count() as i32)
                        .max()
                        .unwrap_or(0)
                }
                // Rule 201.2b: objects with different names each have a name
                // and share none, so nameless objects don't count; names are
                // the ones they have now. Rule 709.4a: each of a split
                // card's names counts (709.5: a Room's unlocked doors').
                Aggregate::DistinctNames => {
                    let (many, cards): (Vec<_>, Vec<_>) =
                        chars().partition(|c| c.all_nonlegendary_creature_names);
                    let mut names: Vec<String> = cards
                        .iter()
                        .flat_map(|c| c.names().map(String::from).collect::<Vec<_>>())
                        .collect();
                    names.sort();
                    names.dedup();
                    // One with every nonlegendary creature card's name counts
                    // once, instead of those it shares a name with.
                    let with_one = many
                        .iter()
                        .map(|m| 1 + names.iter().filter(|n| !m.has_name(n)).count());
                    with_one.chain([names.len()]).max().unwrap_or(0) as i32
                }
                // Rules 709.5c / 709.5j: each unlocked door.
                Aggregate::UnlockedDoors => judged
                    .iter()
                    .map(|(o, _)| o)
                    .filter(|o| o.is_on_battlefield())
                    .map(|o| o.unlocked.len() as i32)
                    .sum(),
            }
        }
        // Rule 607.2d: "the last chosen number".
        // Rule 309.7: "for each different dungeon you've completed".
        Amount::DifferentDungeonsCompleted => {
            crate::mechanics::dungeon::distinct_completed(s, ctx.controller) as i32
        }
        // Rules 608.2d / 101.4: "that player's" number, when each player
        // chose one as this resolves.
        Amount::ChosenNumber => ctx
            .that_player
            .and_then(|p| ctx.secret_numbers.iter().find(|n| n.player == p))
            .map(|n| n.number)
            .or(ctx.chosen_number)
            .or_else(|| {
                Asker::of(ctx)
                    .source_object(s)
                    .and_then(|o| o.chosen_number)
            })
            .unwrap_or(0) as i32,
        Amount::GuessedNumber => ctx.guessed_number.unwrap_or(0) as i32,
        Amount::GreatestNotedThisTurn => {
            crate::mechanics::noted_mana_value::greatest_this_turn(s, ctx.source) as i32
        }
        Amount::LifePaidAsEntered => Asker::of(ctx)
            .source_object(s)
            .and_then(|o| o.life_paid_on_entry)
            .unwrap_or(0) as i32,
        Amount::LifeOf(who) => players(s, ctx, *who)
            .first()
            .map(|p| s.player(*p).life)
            .unwrap_or(0),
        Amount::StartingLife => s.starting_life,
        // Rule 106.4: the mana still in the pool.
        Amount::UnspentManaOf(who) => players(s, ctx, *who)
            .first()
            .map(|p| s.player(*p).mana_pool.total() as i32)
            .unwrap_or(0),
        // Rule 106.4.
        Amount::UnspentManaOfType(who, kind) => players(s, ctx, *who)
            .first()
            .map(|p| s.player(*p).mana_pool.get(*kind) as i32)
            .unwrap_or(0),
        // Rules 700.1 / 603.10: a look back at the window's events, the
        // pattern's references ("that player", its targets) bound to this
        // resolution (608.2h).
        Amount::CountEvents { event, window } => {
            crate::engine::history::count(s, event, *window, crate::engine::asker::Asker::of(ctx))
        }
        Amount::DifferentAmounts { event, window } => crate::engine::history::different_amounts(
            s,
            event,
            *window,
            crate::engine::asker::Asker::of(ctx),
        ),
        Amount::SumEvents { event, window } => {
            crate::engine::history::sum(s, event, *window, crate::engine::asker::Asker::of(ctx))
        }
        // Rules 120.4b / 120.10.
        Amount::SumExcessDamage { event, window } => crate::engine::history::sum_excess(
            s,
            event,
            *window,
            crate::engine::asker::Asker::of(ctx),
        ),
        // Rules 508.1 / 207.2c.
        Amount::AttackersTotalPower { event, window } => crate::engine::history::attackers_power(
            s,
            event,
            *window,
            crate::engine::asker::Asker::of(ctx),
        ),
        Amount::CardTypesAmongEvents { event, window } => crate::engine::history::card_types_among(
            s,
            event,
            *window,
            crate::engine::asker::Asker::of(ctx),
        )
        .len() as i32,
        // Rules 700.1 / 400.7: each different object once.
        Amount::CountDistinct {
            event,
            window,
            role,
        } => crate::engine::history::count_distinct(
            s,
            event,
            *window,
            *role,
            crate::engine::asker::Asker::of(ctx),
        ),
        Amount::GreatestDamageBySourceToRecipient { window } => {
            crate::engine::history::greatest_damage_by_source_to_recipient(
                s,
                *window,
                crate::engine::asker::Asker::of(ctx),
            )
        }
        // Rules 700.1 / 400.7: each object's own total.
        Amount::GreatestSumOfOne {
            event,
            window,
            role,
        } => crate::engine::history::greatest_sum_of_one(
            s,
            event,
            *window,
            *role,
            crate::engine::asker::Asker::of(ctx),
        ),
        // Rules 602.2b / 106.3: the mana spent on the resolving ability's
        // activation cost.
        Amount::ManaSpentToActivate(measure) => {
            mana_spent_measure(s, ctx, measure, &ctx.mana_spent, &ctx.mana_spent_sources)
        }
        // Rules 602.2b / 119.4: as the event of activating it recorded.
        Amount::LifePaidToActivate => ctx
            .that(That::TriggeringOther)
            .and_then(|ability| {
                let activations = crate::event::EventKind::AbilityActivated;
                s.history.this_turn.find_last(activations, |e| match e {
                    crate::event::GameEvent::AbilityActivated {
                        ability: Some(a),
                        life_paid,
                        ..
                    } if *a == ability => Some(*life_paid as i32),
                    _ => None,
                })
            })
            .unwrap_or(0),
        Amount::ThisAbilityResolutionsThisTurn => ctx
            .this_ability()
            .and_then(|this| {
                crate::lookups::note_resolutions();
                let times = &s.noted_on(ctx.source)?.ability_resolutions_this_turn;
                Some(times.iter().find(|(a, _)| *a == this)?.1)
            })
            .unwrap_or(0) as i32,
        Amount::LastExcessDamage => ctx.last_excess,
        Amount::EventExcessDamage => ctx.event_excess,
        // Rules 603.2 / 702.24a: the mana the triggering event spent.
        Amount::EventManaSpent(measure) => {
            mana_spent_measure(s, ctx, measure, &ctx.event_mana, &[])
        }
        Amount::LastCount => ctx.last_count.unwrap_or(0),
        Amount::Called(name) => ctx.known(*name).map_or(0, |o| o.count),
        Amount::ExcessNamed(name) => ctx.known(*name).map_or(0, |o| o.excess),
        Amount::Listings => ctx.listings,
        // Rule 601.2c: the targets chosen, an object or player chosen for
        // several instances of "target" being one target (Hinata,
        // Dawn-Crowned's ruling: "target creature" twice, both the same
        // creature, is one target). Rule 608.2b: as the spell or ability
        // resolves, one that became illegal (`None`) isn't counted: the
        // effect doesn't affect it (Fireball's ruling: "the division
        // involves only targets that are still legal as Fireball
        // resolves").
        Amount::TargetsChosen => {
            let mut seen: Vec<Target> = vec![];
            for t in ctx.chosen_targets().iter().flatten() {
                if *t != Target::Unchosen && !seen.contains(t) {
                    seen.push(*t);
                }
            }
            seen.len() as i32
        }
        // Rule 107.1a: rounded the way the card says.
        Amount::Quotient { of, by, round_up } => {
            let n = amount(s, ctx, of);
            let d = amount(s, ctx, by);
            if d <= 0 {
                0
            } else if *round_up {
                n.div_euclid(d) + i32::from(n.rem_euclid(d) != 0)
            } else {
                n.div_euclid(d)
            }
        }
        Amount::Scaled(inner, factor) => amount(s, ctx, inner).saturating_mul(*factor),
        Amount::Half { of, round_up } => {
            let n = amount(s, ctx, of);
            if *round_up {
                n.div_euclid(2) + n.rem_euclid(2)
            } else {
                n.div_euclid(2)
            }
        }
        Amount::Plus(inner, n) => amount(s, ctx, inner) + n,
        // Rule 107.1a: a fraction is rounded the way the card says.
        Amount::DividedBy {
            of,
            divisor,
            round_up,
        } => {
            let n = amount(s, ctx, of);
            let d = (*divisor).max(1);
            if *round_up {
                n.div_euclid(d) + i32::from(n.rem_euclid(d) != 0)
            } else {
                n.div_euclid(d)
            }
        }
        Amount::Minus(a, b) => amount(s, ctx, a) - amount(s, ctx, b),
        Amount::Product(a, b) => amount(s, ctx, a).saturating_mul(amount(s, ctx, b)),
        // Rule 107.1: the smallest of the numbers.
        Amount::Min(amounts) => amounts.iter().map(|a| amount(s, ctx, a)).min().unwrap_or(0),
        Amount::IfElse {
            condition,
            then,
            otherwise,
        } => {
            if condition_holds_with(s, condition, ctx) {
                amount(s, ctx, then)
            } else {
                amount(s, ctx, otherwise)
            }
        }
        // Rule 404.1: "for each graveyard with ...": each player's.
        Amount::CountPlayers {
            players: who,
            condition,
        } => players(s, ctx, *who)
            .into_iter()
            .filter(|p| {
                let mut bound = ctx.clone();
                bound.that_player = Some(*p);
                condition_holds_with(s, condition, &bound)
            })
            .count() as i32,
        // Rule 608.2h: each player's number, the greatest of them.
        Amount::GreatestForPlayers {
            players: who,
            amount: each,
        } => players(s, ctx, *who)
            .into_iter()
            .map(|p| {
                let mut bound = ctx.clone();
                bound.that_player = Some(p);
                amount(s, &bound, each)
            })
            .max()
            .unwrap_or(0),
        // Rule 500.1: the turns the player has taken.
        Amount::StartingDeckSize(who) => players(s, ctx, *who)
            .first()
            .map_or(0, |p| s.player(*p).starting_deck_size as i32),
        Amount::SpellsCastThisGame(who) => players(s, ctx, *who)
            .first()
            .map_or(0, |p| s.player(*p).spells_cast_this_game as i32),
        Amount::TurnsTaken(who) => players(s, ctx, *who)
            .first()
            .map_or(0, |p| s.player(*p).turns_taken as i32),
        Amount::HandAsTurnBegan(who) => players(s, ctx, *who)
            .first()
            .map_or(0, |p| s.player(*p).hand_as_turn_began as i32),
        // Rule 702.179f: no speed is 0.
        Amount::Speed(who) => players(s, ctx, *who)
            .first()
            .map_or(0, |p| s.player(*p).speed.unwrap_or(0) as i32),
        // Rule 701.54c.
        Amount::Votes(what) => crate::mechanics::vote::count(s, ctx, what),
        Amount::RingTempted(who) => players(s, ctx, *who)
            .first()
            .map_or(0, |p| s.player(*p).ring_tempted as i32),
        // Rule 122.1: the player's counters of that kind (poison, 122.1f;
        // energy, 107.14).
        Amount::PlayerCounters(who, kind) => players(s, ctx, *who)
            .first()
            .map_or(0, |p| s.player(*p).counter(kind) as i32),
        // Rule 122.1: every kind together, of each player this names.
        Amount::PlayerCountersOfAllKinds(who) => players(s, ctx, *who)
            .iter()
            .flat_map(|p| s.player(*p).counters.values())
            .sum::<u32>() as i32,
        // Rule 601.2i: the number determined as the spell became cast
        // (608.2h: not again now).
        // While the card is still being cast, "as you cast" is now.
        Amount::WhenCast(a) => match s.last_known_object(ctx.source) {
            Some(o)
                if matches!(
                    o.zone,
                    Zone::Hand(_) | Zone::Library(_) | Zone::Graveyard(_) | Zone::Exile
                ) =>
            {
                amount(s, ctx, a)
            }
            _ => cast_by_you(s, ctx)
                .and_then(|o| {
                    o.held_as_cast.iter().find_map(|c| match c {
                        Condition::AmountEquals { amount, n } if amount == &**a => Some(*n),
                        _ => None,
                    })
                })
                .unwrap_or(0),
        },
        // Rule 700.5: the mana symbols of those colors among the mana costs
        // of permanents you control (a hybrid symbol of either color counts
        // once); 700.5a: from the copiable values, with control changes
        // applied, but no other effects.
        Amount::Devotion(colors) => devotion(s, ctx.controller, colors),
        // Rule 702.29a: each time a card with that name was cycled.
        Amount::TimesCycledThisGame(name) => s
            .player(ctx.controller)
            .cycled_this_game
            .iter()
            .filter(|n| *n == name)
            .count() as i32,
        // Rules 700.5 / 106.1a: to the color chosen for the mana.
        Amount::DevotionToChosenColor => ctx
            .mana_choice
            .and_then(|m| m.color())
            .map_or(0, |c| devotion(s, ctx.controller, &[c])),
    }
}

/// Rule 700.5: `player`'s devotion to `colors`: the mana symbols of those
/// colors among the mana costs of the permanents they control (a hybrid
/// symbol counts once), plus the effects that modify devotion (700.5a).
/// Both read the permanents' copiable values (700.5a, 708.2: after copy
/// effects, before other effects).
pub(crate) fn devotion(s: &GameState, player: PlayerId, colors: &[crate::mana::Color]) -> i32 {
    let mut symbols = 0;
    let mut modifier = 0;
    for o in s.permanents().filter(|o| o.controller == player) {
        let card = o.copiable_values();
        if let Some(cost) = &card.mana_cost {
            symbols += cost
                .symbols
                .iter()
                .filter(|sym| match sym {
                    crate::mana::ManaSymbol::Colored(c)
                    | crate::mana::ManaSymbol::Phyrexian(c)
                    | crate::mana::ManaSymbol::MonoHybrid(c)
                    | crate::mana::ManaSymbol::ColorlessHybrid(c) => colors.contains(c),
                    crate::mana::ManaSymbol::Hybrid(a, b)
                    | crate::mana::ManaSymbol::HybridPhyrexian(a, b) => {
                        colors.contains(a) || colors.contains(b)
                    }
                    _ => false,
                })
                .count() as i32;
        }
        modifier += card
            .abilities
            .iter()
            .map(|a| match a {
                crate::ability::Ability::Static(
                    crate::ability::StaticAbility::DevotionModifier(n),
                ) => *n,
                _ => 0,
            })
            .sum::<i32>();
    }
    symbols + modifier
}

/// Rule 205.3m: the creature types an object has, every one of them if it
/// is every creature type.
pub(super) fn creature_types(card: &crate::card::CardDefinition) -> Vec<&'static str> {
    if card.all_creature_types {
        return crate::subtypes::CREATURE_TYPES.to_vec();
    }
    let mut types: Vec<&'static str> = card
        .subtypes
        .iter()
        .filter_map(|t| crate::subtypes::creature_type_named(t))
        .collect();
    types.sort_unstable();
    types.dedup();
    types
}

impl ResolutionContext {
    /// What a question asked while following these instructions calls the
    /// objects it chooses among: `filter`, in which `you` is "you", with
    /// its numbers as they are now (rule 608.2h). The objects it names by
    /// id have no words, and the player asked may not know them.
    pub(crate) fn wanted(
        &self,
        s: &GameState,
        filter: &ObjectFilter,
        you: PlayerId,
    ) -> Option<crate::state::Wanted> {
        struct NoIds;
        impl crate::walk::Visitor for NoIds {
            fn filter(&mut self, f: &mut ObjectFilter) -> bool {
                f.all.retain(|p| match p {
                    Predicate::ObjectIn(_) => false,
                    Predicate::Not(p) => !matches!(**p, Predicate::ObjectIn(_)),
                    _ => true,
                });
                true
            }
        }
        let mut filter = self.capture(s, filter);
        crate::walk::Walk::walk(&mut filter, &mut NoIds);
        Some(crate::state::Wanted {
            filter,
            you,
            any_number: false,
        })
    }

    /// `wanted` for "any number of" what `filter` describes, when
    /// `any_number`.
    pub(crate) fn wanted_number(
        &self,
        s: &GameState,
        filter: &ObjectFilter,
        you: PlayerId,
        any_number: bool,
    ) -> Option<crate::state::Wanted> {
        self.wanted(s, filter, you)
            .map(|wanted| crate::state::Wanted {
                any_number,
                ..wanted
            })
    }

    /// `wanted` for the objects an instruction names, when it describes
    /// them.
    pub(crate) fn wanted_among(
        &self,
        s: &GameState,
        what: &Objects,
    ) -> Option<crate::state::Wanted> {
        match what {
            Objects::Matching(filter) => self.wanted(s, filter, self.controller),
            _ => None,
        }
    }
}

pub(super) fn matching(
    s: &GameState,
    ctx: &ResolutionContext,
    filter: &ObjectFilter,
) -> Vec<ObjectId> {
    let mut ids = targets::matching_objects(s, filter, Asker::of(ctx));
    // Rule 608.2h: named objects ("each of those permanents", the targets)
    // that have left the battlefield during this resolution are judged as
    // they last existed there ("destroy them. For each of those
    // permanents, its controller ..."); they are found by their old ids,
    // which no effect can move again (400.7).
    if matches!(
        filter.zone,
        crate::target::FilterZone::Battlefield | crate::target::FilterZone::Any
    ) {
        for id in filter
            .all
            .iter()
            .filter_map(|p| Asker::of(ctx).named_objects(s, p))
            .flatten()
        {
            if s.object(id).is_none()
                && !ids.contains(&id)
                && s.last_known
                    .get(&id)
                    .is_some_and(|o| o.zone == Zone::Battlefield)
                && targets::matches_now_or_last_known(s, filter, id, Asker::of(ctx))
            {
                ids.push(id);
            }
        }
    }
    ids
}

/// Expands a multi-player effect into one effect per player, queued in
/// APNAP order (the order `players` returns), so each player's choice is
/// asked in turn, knowing the choices made before it (rule 101.4b).
pub(super) fn per_player(
    s: &GameState,
    ctx: &ResolutionContext,
    who: PlayerRef,
    queue: &mut VecDeque<Effect>,
    make: impl Fn(PlayerId) -> Effect,
) -> Option<PlayerId> {
    if let PlayerRef::Specific(p) = who {
        return Some(p);
    }
    for p in players(s, ctx, who).into_iter().rev() {
        queue.push_front(make(p));
    }
    None
}

/// `per_player` for an instruction whose numbers are each player's own
/// (rules 101.4 / 608.2c: "each player discards half the cards in their
/// hand"): told to each of several players (`PlayerRef::is_each`), each
/// part runs with "that player" bound to the player it's for. All the
/// parts are queued before any runs, so with the 101.4 batch each number
/// is computed as that player chooses, before anyone performs.
pub(super) fn per_instructed_player(
    s: &GameState,
    ctx: &ResolutionContext,
    who: PlayerRef,
    queue: &mut VecDeque<Effect>,
    make: impl Fn(PlayerId) -> Effect,
) -> Option<PlayerId> {
    if !who.is_each() {
        return per_player(s, ctx, who, queue, make);
    }
    let previous = ctx.that_player;
    for p in players(s, ctx, who).into_iter().rev() {
        queue.push_front(Effect::BindPlayer(previous));
        queue.push_front(make(p));
        queue.push_front(Effect::BindPlayer(Some(p)));
    }
    None
}

/// The cards `searcher` searches in `owner`'s library (rule 701.23a):
/// all of it, unless a replacement effect has them search only its top
/// cards instead (701.23f; the search is still of the library).
fn searched(s: &GameState, searcher: PlayerId, owner: PlayerId) -> Vec<ObjectId> {
    use crate::ability::{Instead, ProposedEvent, StaticAbility};
    let library = &s.player(owner).library;
    let top = crate::engine::replacement::static_replacements(s, None, |e| {
        matches!(e, ProposedEvent::SearchLibrary { .. })
    })
    .into_iter()
    .filter_map(|(src, _, st)| match st {
        StaticAbility::Replace {
            event: ProposedEvent::SearchLibrary { who, .. },
            instead: Instead::SearchTopCards(n),
        } if GameState::who_ok(who, searcher, src.controller) => Some(n as usize),
        _ => None,
    })
    .min();
    match top {
        Some(n) => library.iter().take(n).copied().collect(),
        None => library.clone(),
    }
}

/// The cards an effect looks at (rule 401.5 / 701.20a / 701.23a).
pub(super) fn looked_cards(
    s: &GameState,
    ctx: &ResolutionContext,
    chooser: PlayerId,
    from: &CardSource,
) -> Vec<ObjectId> {
    match from {
        CardSource::TopOfLibrary(n) => s
            .player(chooser)
            .library
            .iter()
            .take(*n as usize)
            .copied()
            .collect(),
        CardSource::TopOfLibraryAmount(a) => {
            let n = amount(s, ctx, a).max(0) as usize;
            s.player(chooser).library.iter().take(n).copied().collect()
        }
        CardSource::Library => searched(s, chooser, chooser),
        CardSource::HandOf(who) => players(s, ctx, *who)
            .first()
            .map(|p| s.player(*p).hand.clone())
            .unwrap_or_default(),
        CardSource::Graveyard => s.player(chooser).graveyard.clone(),
        CardSource::LibraryOf(who) => players(s, ctx, *who)
            .first()
            .map(|p| searched(s, chooser, *p))
            .unwrap_or_default(),
        CardSource::TopOfLibraryOf { of, count } => players(s, ctx, *of)
            .first()
            .map(|p| {
                s.player(*p)
                    .library
                    .iter()
                    .take(*count as usize)
                    .copied()
                    .collect()
            })
            .unwrap_or_default(),
        CardSource::HandAndGraveyard => {
            let p = s.player(chooser);
            p.hand.iter().chain(&p.graveyard).copied().collect()
        }
        CardSource::GraveyardOf(who) => players(s, ctx, *who)
            .first()
            .map(|p| s.player(*p).graveyard.clone())
            .unwrap_or_default(),
        // Rule 700.3c: they stay on the battlefield, in timestamp order.
        CardSource::PermanentsOf(who) => players(s, ctx, *who)
            .first()
            .map(|p| {
                let mut ids: Vec<(u64, ObjectId)> = s
                    .permanents()
                    .filter(|o| o.controller == *p)
                    .map(|o| (o.timestamp, o.id))
                    .collect();
                ids.sort();
                ids.into_iter().map(|(_, id)| id).collect()
            })
            .unwrap_or_default(),
        // Rule 700.3c: they stay where they are.
        CardSource::Matching(filter) => {
            crate::engine::targets::matching_objects(s, filter, Asker::of(ctx))
        }
        // Rules 701.17c / 400.7j: the cards just moved, found in the public
        // zone each went to (exile, if a replacement sent it there).
        CardSource::LastMoved | CardSource::Those(_) => match from {
            CardSource::Those(what) => object_ids(s, ctx, what),
            _ => ctx.last_moved.clone(),
        }
        .into_iter()
        .filter(|id| {
            s.object(*id).is_some_and(|o| {
                !matches!(o.zone, Zone::Library(_) | Zone::Hand(_) | Zone::PhasedOut)
            })
        })
        .collect(),
        // Rule 701.23a: each zone searched, all their cards.
        CardSource::Several(parts) => parts
            .iter()
            .flat_map(|part| looked_cards(s, ctx, chooser, part))
            .collect(),
    }
}

/// The players whose libraries looking at `from` searches (rule 701.23a).
pub(super) fn searched_libraries(
    s: &GameState,
    ctx: &ResolutionContext,
    chooser: PlayerId,
    from: &CardSource,
) -> Vec<PlayerId> {
    match from {
        CardSource::Library => vec![chooser],
        CardSource::LibraryOf(who) => players(s, ctx, *who).into_iter().take(1).collect(),
        CardSource::Several(parts) => {
            let mut out = vec![];
            for part in parts {
                for p in searched_libraries(s, ctx, chooser, part) {
                    if !out.contains(&p) {
                        out.push(p);
                    }
                }
            }
            out
        }
        _ => vec![],
    }
}

/// The objects an `Objects` reference denotes right now (rule 608.2h),
/// each with how many times it was listed as a target (one, except for
/// divided effects, 601.2d). Rule 702.26b: not a phased-out permanent,
/// which nothing affects ("put a counter on it", once it phased out in
/// response).
pub(super) fn objects(
    s: &GameState,
    ctx: &ResolutionContext,
    what: &Objects,
) -> Vec<(ObjectId, i32)> {
    let mut denoted = objects_denoted(s, ctx, what);
    denoted.retain(|(id, _)| s.object(*id).is_none_or(|o| o.zone != Zone::PhasedOut));
    denoted
}

fn objects_denoted(s: &GameState, ctx: &ResolutionContext, what: &Objects) -> Vec<(ObjectId, i32)> {
    let one = |ids: Vec<ObjectId>| ids.into_iter().map(|id| (id, 1)).collect::<Vec<_>>();
    match what {
        Objects::This => one(this_now(s, ctx).into_iter().collect()),
        Objects::Target(i) => one(ctx.object_target(*i).into_iter().collect()),
        Objects::TargetsOfInstance(_) => one(targets_of_instance(ctx, what).collect()),
        Objects::EachTarget => {
            let mut listed: Vec<(ObjectId, i32)> = vec![];
            for id in ctx
                .chosen_targets()
                .iter()
                .flatten()
                .filter_map(|t| match t {
                    Target::Object(id) => Some(*id),
                    _ => None,
                })
            {
                match listed.iter_mut().find(|(x, _)| *x == id) {
                    Some(entry) => entry.1 += 1,
                    None => listed.push((id, 1)),
                }
            }
            listed
        }
        // Rules 608.2h / 113.7a: an Aura sacrificed to pay for its own
        // ability ("Sacrifice this Aura: exile enchanted creature") still
        // refers to what it enchanted, through its last known information.
        Objects::Attached => one(s
            .last_known_object(ctx.source)
            .and_then(|o| o.attached_to)
            .into_iter()
            .collect()),
        Objects::Matching(filter) => one(matching(s, ctx, filter)),
        // Rules 700.1 / 608.2h.
        Objects::InEvents {
            event,
            window,
            role,
        } => one(crate::engine::history::with_role(
            s,
            event,
            *window,
            *role,
            Asker::of(ctx),
        )),
        // The one resolving has left the stack (608.2n, 608.2m).
        Objects::OnStack { spells, abilities } => one(s
            .stack
            .iter()
            .rev()
            .filter_map(|e| match &e.source {
                crate::stack::StackSource::Spell(id) => spells
                    .as_ref()
                    .is_some_and(|f| targets::object_matches(s, f, *id, Asker::of(ctx)))
                    .then_some(*id),
                crate::stack::StackSource::Ability { .. } => e.ability_id.filter(|_| {
                    abilities
                        .is_some_and(|who| GameState::who_ok(who, e.controller, ctx.controller))
                }),
            })
            .collect()),
        Objects::ExiledWithThis => one(linked_exiled(s, ctx.source)),
        Objects::LinkedToThis => {
            // Rule 607.2c, looking back like `linked_exiled` (603.10a).
            let mut linked = s
                .object(ctx.source)
                .map(|o| o.linked_objects.clone())
                .unwrap_or_default();
            if !s.object(ctx.source).is_some_and(|o| o.is_on_battlefield())
                && let Some(old) = s.last_known.get(&ctx.source)
            {
                linked.extend(old.linked_objects.iter().copied());
            }
            one(linked
                .into_iter()
                .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
                .collect())
        }
        Objects::LastMoved => one(ctx.last_moved.clone()),
        Objects::MostVoted => one(crate::mechanics::vote::voted_for(&ctx.votes, true)),
        Objects::VotedFor => one(crate::mechanics::vote::voted_for(&ctx.votes, false)),
        Objects::LastSacrificed => one(ctx.last_sacrificed.into_iter().collect()),
        // Rule 400.7j: the objects that paid the cost, as they are now.
        Objects::PaidForCost => one(ctx.paid_for_cost.clone()),
        // Rule 608.2h: the object each was before it moved (400.7).
        Objects::PermanentsPaidForCost => one(ctx
            .paid_for_cost
            .iter()
            .map(|id| match s.object(*id) {
                // One tapped or untapped for it hasn't moved.
                Some(o) if o.is_on_battlefield() => *id,
                Some(o) => o.former_id().unwrap_or(*id),
                None => *id,
            })
            .collect()),
        Objects::ConvokedThis => one(s
            .object(ctx.source)
            .or_else(|| s.last_known_object(ctx.source))
            .map(|o| o.costs_paid.convoked.clone())
            .unwrap_or_default()),
        Objects::LastChosen => one(ctx.last_chosen.clone()),
        Objects::Called(name) => {
            let mut listed: Vec<(ObjectId, i32)> = vec![];
            for id in ctx.known(*name).map_or(&[][..], |o| &o.objects) {
                match listed.iter_mut().find(|(x, _)| x == id) {
                    Some(entry) => entry.1 += 1,
                    None => listed.push((*id, 1)),
                }
            }
            listed
        }
        // Rules 608.2c / 400.7: those still the same objects.
        Objects::Tracked => one(ctx
            .tracked
            .iter()
            .copied()
            .filter(|id| s.object(*id).is_some())
            .collect()),
        Objects::LastTapped => one(ctx.last_tapped.clone()),
        Objects::DamageSource => one(ctx.damage_source.into_iter().collect()),
        Objects::Triggering => one(ctx.triggering_object().into_iter().collect()),
        Objects::TriggeringOther => one(ctx.that(That::TriggeringOther).into_iter().collect()),

        // Rules 611.3a / 613.4c: the object the static ability's effect is
        // being applied to.
        Objects::Affected => one(ctx.affected.into_iter().collect()),
        Objects::ReturnedForCost => one(s
            .last_known_object(ctx.source)
            .and_then(|o| o.costs_paid.returned)
            .into_iter()
            .collect()),
        // Rules 400.7d / 400.7j: remembered from the spell it was.
        Objects::DiscardedForCost => one(s
            .last_known_object(ctx.source)
            .map(|o| o.costs_paid.discarded.clone())
            .unwrap_or_default()),
        // Rules 400.7d / 608.2h: likewise, as they last existed.
        Objects::SacrificedForCost => one(s
            .last_known_object(ctx.source)
            .map(|o| o.costs_paid.sacrificed.clone())
            .unwrap_or_default()),
        Objects::ExiledForCost => one(ctx
            .paid_for_cost
            .iter()
            .copied()
            .filter(|id| s.object(*id).is_some_and(|o| o.zone == Zone::Exile))
            .collect()),
        // Rule 400.7h: the spells the cards became, still on the stack.
        // Rules 701.6a / 113.7a: the countered abilities' sources, still on
        // the battlefield as the same objects.
        Objects::CounteredAbilitySources => one(ctx
            .countered
            .iter()
            .filter(|e| e.ability_id.is_some())
            .map(|e| e.source_object())
            .filter(|id| s.object(*id).is_some_and(|o| o.is_on_battlefield()))
            .collect()),
        Objects::CastThisWay => one(ctx
            .cast_this_way
            .iter()
            .copied()
            .filter(|id| s.object(*id).is_some_and(|o| o.zone == Zone::Stack))
            .collect()),
        Objects::TargetsOf(i) => one(ctx.targets_of(s, i)),
        Objects::CopiedBy(tokens) => one(object_ids(s, ctx, tokens)
            .into_iter()
            .filter_map(|token| ctx.copied_by(token))
            .collect()),
        Objects::TargetAsChosen(i) => one(ctx.object_target_as_chosen(s, *i).into_iter().collect()),
        Objects::ChosenForCost => one(s
            .last_known_object(ctx.source)
            .and_then(|o| o.costs_paid.chosen)
            .into_iter()
            .collect()),
        Objects::TopOfLibrary { of, count } => {
            let n = amount(s, ctx, count.as_ref()).max(0) as usize;
            one(players(s, ctx, *of)
                .into_iter()
                .flat_map(|p| {
                    s.player(p)
                        .library
                        .iter()
                        .take(n)
                        .copied()
                        .collect::<Vec<_>>()
                })
                .collect())
        }
        Objects::BottomOfLibrary { of, count } => {
            let n = amount(s, ctx, count.as_ref()).max(0) as usize;
            one(players(s, ctx, *of)
                .into_iter()
                .flat_map(|p| {
                    s.player(p)
                        .library
                        .iter()
                        .rev()
                        .take(n)
                        .copied()
                        .collect::<Vec<_>>()
                })
                .collect())
        }
    }
}

/// "This [object]". Rule 400.7: an object that moves to another zone is a
/// new object the ability doesn't find, except the one its source had
/// already become as the ability was put on the stack (400.7e-f: it
/// triggered on that move, "when this dies, return it to its owner's hand";
/// 400.7j: the move paid its cost). A spell is still the object it was as
/// it resolves ("shuffle [this card] into its owner's library", 608.2n).
fn this_now(s: &GameState, ctx: &ResolutionContext) -> Option<ObjectId> {
    match ctx.this_found {
        Some(found) => Some(found),
        None => s.current_id(ctx.source),
    }
}

/// Whether `id` is what "this" denotes for `ctx` now (`this_now`).
pub(super) fn this_is(s: &GameState, ctx: &ResolutionContext, id: ObjectId) -> bool {
    this_now(s, ctx) == Some(id)
}

/// Rules 607.1 / 607.2a: the cards still in exile that the source's linked
/// ability exiled "with" it. An ability of a permanent that left the
/// battlefield ("when this leaves the battlefield, return the exiled card")
/// looks back in time (603.10a): it is an ability of the permanent as it
/// last existed, so it finds that permanent's cards through last known
/// information. The object the source became elsewhere is a new object
/// (400.7) whose own abilities aren't linked to them.
pub(super) fn linked_exiled(s: &GameState, source: ObjectId) -> Vec<ObjectId> {
    // Rules 610.3 / 607.2a: cards it exiled "until it leaves the
    // battlefield" were exiled with it too.
    let exiled = |o: &crate::object::GameObject| {
        o.exiled_with
            .iter()
            .chain(&o.exiled_until_leaves)
            .copied()
            .collect::<Vec<_>>()
    };
    let mut linked = s.object(source).map(exiled).unwrap_or_default();
    if !s.object(source).is_some_and(|o| o.is_on_battlefield())
        && let Some(old) = s.last_known.get(&source)
    {
        linked.extend(exiled(old));
    }
    linked.dedup();
    linked
        .into_iter()
        .filter(|id| s.object(*id).is_some_and(|o| o.zone == Zone::Exile))
        .collect()
}

/// Just the ids.
pub(crate) fn object_ids(s: &GameState, ctx: &ResolutionContext, what: &Objects) -> Vec<ObjectId> {
    objects(s, ctx, what)
        .into_iter()
        .map(|(id, _)| id)
        .collect()
}

/// The objects a reference names, to ask how they are or how they last were
/// (rules 113.7a / 608.2h): "this" is named even where nothing is left of it
/// (a token that died, rule 111.7), which [`object_ids`] leaves out, as
/// nothing can be done to it any more.
pub(super) fn objects_as_known(
    s: &GameState,
    ctx: &ResolutionContext,
    what: &Objects,
) -> Vec<ObjectId> {
    if matches!(what, Objects::This) && this_now(s, ctx).is_none() {
        return vec![ctx.source];
    }
    object_ids(s, ctx, what)
}

/// The objects an instruction moves to another zone. Rule 713.8c: where it
/// finds the card a melded permanent became ("return it to the
/// battlefield"), it finds both and does the same to each. Only what moves
/// them asks this: what asks about the permanent it was (its power, how many
/// there were, 713.8e) still finds one object, through [`object_ids`]. A card
/// that was itself chosen, targeted or picked out where it is ("each creature
/// card in your graveyard") is that card alone.
pub(super) fn cards_to_move(
    s: &GameState,
    ctx: &ResolutionContext,
    what: &Objects,
) -> Vec<ObjectId> {
    let ids = object_ids(s, ctx, what);
    let itself = |id: &ObjectId| match what {
        Objects::Matching(_) => true,
        Objects::LastChosen => ctx.last_chosen.contains(id),
        Objects::Called(n) => ctx
            .known(*n)
            .is_some_and(|o| !o.moved && o.objects.contains(id)),
        Objects::Target(_) | Objects::EachTarget | Objects::TargetsOfInstance(_) => {
            ctx.chosen_targets.contains(&Target::Object(*id))
        }
        _ => false,
    };
    let mut all: Vec<ObjectId> = Vec::with_capacity(ids.len());
    for id in ids {
        let found = match itself(&id) {
            true => vec![id],
            false => crate::mechanics::meld::with_other_melded_cards(s, vec![id]),
        };
        for id in found {
            if !all.contains(&id) {
                all.push(id);
            }
        }
    }
    all
}

/// Rule 400.7j: a target an instruction moved to a public zone is found
/// there by the rest of the effect when it refers to that same target
/// ("exile target creature, then return it"): the instance of "target" the
/// instruction acted on (every instance, for "each target") now denotes the
/// new object. Another instance of "target" that chose the same object
/// doesn't follow it (rules 115.3, 400.7, 608.2b: it's no longer in the zone
/// it was in when it was targeted, so it's illegal for that part).
pub(super) fn follow_target(
    ctx: &mut ResolutionContext,
    what: &Objects,
    old: ObjectId,
    new: ObjectId,
) {
    let indices: Vec<usize> = match what {
        Objects::Triggering | Objects::TriggeringOther => {
            let role = match what {
                Objects::Triggering => &mut ctx.roles.object,
                _ => &mut ctx.roles.other,
            };
            if *role == Some(Target::Object(old)) {
                *role = Some(Target::Object(new));
            }
            return;
        }
        Objects::Target(i) => vec![*i],
        Objects::EachTarget | Objects::TargetsOfInstance(_) => (0..ctx.targets.len()).collect(),
        _ => return,
    };
    for i in indices {
        if let Some(t) = ctx.targets.get_mut(i).and_then(|t| t.as_mut())
            && *t == Target::Object(old)
        {
            *t = Target::Object(new);
        }
    }
}

/// Remembers what a zone-changing instruction did, for "those cards" /
/// "that many" in later instructions (rule 400.7j). Rules 713.8c / 713.8e:
/// a melded permanent that moved is one object that moved ("that many"),
/// and "those cards" finds both cards it became.
pub(super) fn moved(s: &GameState, ctx: &mut ResolutionContext, ids: Vec<ObjectId>) {
    ctx.last_count = Some(ids.len() as i32);
    ctx.last_moved = crate::mechanics::meld::with_other_melded_cards(s, ids);
}

/// Rules 601.2h / 602.2b: a measure of the mana `spent` (one entry per
/// mana) that paid a cost, whose sources were `sources`.
fn mana_spent_measure(
    s: &GameState,
    ctx: &ResolutionContext,
    measure: &crate::effect::ManaSpent,
    spent: &[crate::mana::ManaType],
    sources: &[crate::object::ManaSpentFrom],
) -> i32 {
    use crate::effect::ManaSpent as M;
    match measure {
        M::Total => spent.len() as i32,
        // Rules 105.1 / 105.2c: the colors among that mana.
        M::Colors => {
            let mut colors: Vec<crate::mana::ManaType> = spent
                .iter()
                .copied()
                .filter(|m| *m != crate::mana::ManaType::Colorless)
                .collect();
            colors.sort();
            colors.dedup();
            colors.len() as i32
        }
        M::OfType(kind) => spent.iter().filter(|m| *m == kind).count() as i32,
        M::OfTypes(kinds) => spent.iter().filter(|m| kinds.contains(m)).count() as i32,
        // Rule 106.3: each source as it was when the mana was spent.
        M::FromSources(filter) => sources
            .iter()
            .filter(|m| {
                targets::matches_last_known(
                    s,
                    filter,
                    &m.as_spent.card,
                    m.as_spent.controller,
                    m.as_spent.token,
                    m.source,
                    Asker::of(ctx),
                )
            })
            .map(|m| m.amount as i32)
            .sum(),
    }
}
