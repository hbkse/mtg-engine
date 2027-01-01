//! How a permanent enters the battlefield, and what is chosen for it then (rules 110.5, 614.12).

use super::{
    InsteadOfEntering, attach, chosen_card_name, conditional_exceptions, copied_object_counters,
    copy_with_exceptions, enchants_player_ok, end_granted_player_abilities, move_object,
    never_entered, note_chosen_object, permanent_types_as, without_on_battlefield,
};
use crate::ability::{Ability, EnterChoiceKind, Instead, ProposedEvent, StaticAbility};
use crate::card::{CardDefinition, CardType};
use crate::engine::ask::{decide, stopped};
use crate::engine::asker::Asker;
use crate::engine::entering::AsItEnters;
use crate::engine::replacement::{Applicable, EffectId};
use crate::engine::resolve::condition_holds;
use crate::engine::{entering, replacement, triggers};
use crate::error::InvalidAction;
use crate::event::GameEvent;
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::name::Name;
use crate::object::{CounterKind, GameObject};
use crate::state::{
    AbilityList, ContinuousEffectKind, Duration, EnteringChoice, GameState, Outcome,
};
use crate::target::{ObjectFilter, Target};
use crate::zone::Zone;

/// An object just arrived on the battlefield: rule 614.12a: if an "as this
/// enters, choose ..." ability needs a decision, the entry waits for it
/// (see `complete_entry`); otherwise replacements apply and "enters"
/// triggers fire now.
pub(super) fn enter_battlefield(s: &mut GameState, id: ObjectId, choose_enchanted: bool) {
    // Rules 614.1c / 616.1c: copy effects first ("they enter as copies of
    // the chosen creature").
    enters_as_copy_of_named(s, id);
    let own = entry_abilities(s, id);
    // A new object (400.7) hasn't paid or declined to pay life yet, nor
    // decided whether to enter as a copy.
    let needs_choice = choose_enchanted
        // Rules 310.9a / 310.12a: a battle's protector, among several.
        || protector_choice(s, id).len() > 1
        // Rules 702.155b / 715.3b: read ahead's chapter.
        || crate::mechanics::read_ahead::chapter_choice(s, id).is_some()
        // Rule 508.4: what it attacks, entering attacking.
        || attack_choice(s, id).is_some()
        // Riot and devour, printed or granted (rule 614.12: as it would
        // exist on the battlefield).
        || own.iter().any(|a| {
            matches!(
                a,
                Ability::Static(
                    StaticAbility::Riot
                        | StaticAbility::Tribute(_)
                        | StaticAbility::Unleash
                        | StaticAbility::Devour { .. }
                        | StaticAbility::AsEntersSacrifice { .. }
                        | StaticAbility::Amplify(_)
                        | StaticAbility::EntersOnlyIf { .. }
                        | StaticAbility::EntersWithCounterChoice { .. }
                )
            )
        })
        // Rule 708.3: a face-down permanent's printed "as this enters"
        // abilities don't apply.
        || s.object(id).is_some_and(|o| {
            o.face_down_as.is_none() && own.iter().any(|a| match a {
                // Rule 708.11: "as this enters or is turned face up".
                Ability::Static(StaticAbility::AlsoAsTurnedFaceUp(_)) => true,
                Ability::Static(StaticAbility::AsEntersChoose { kind, .. }) => {
                    enter_choice_unmade(s, o, *kind, None)
                }
                Ability::Static(StaticAbility::AsEntersChooseSharedCardType { .. }) => {
                    enter_choice_unmade(s, o, EnterChoiceKind::CardType, None)
                }
                Ability::Static(StaticAbility::EntersAsCopy { .. }) => true,
                Ability::Static(StaticAbility::Conditional { ability, .. })
                    if matches!(**ability, StaticAbility::EntersAsCopy { .. }) =>
                {
                    entering_copy(s, o).is_some()
                }
                Ability::Static(StaticAbility::AsEntersBecomes { .. }) => true,
                Ability::Static(StaticAbility::AsEntersPayLife { .. }) => {
                    o.life_paid_on_entry.is_none()
                }
                Ability::Static(StaticAbility::AsEntersExile { .. }) => true,
                Ability::Static(StaticAbility::AsEntersChooseObject { .. }) => true,
                Ability::Static(
                    StaticAbility::BeholdOrEntersTapped { .. }
                    | StaticAbility::MayEnterTapped { .. },
                ) => true,
                _ => false,
            })
        });
    if needs_choice {
        s.entering.push(EnteringChoice {
            object: id,
            looked_at: None,
            life_paid: None,
            copy_decided: false,
            choose_enchanted,
            exile_decided: false,
            object_chosen: false,
            beheld: None,
            tapped_decided: false,
            devoured: None,
            devouring: vec![],
            amplified: vec![],
            may_enter: false,
            held_event: None,
            zone_was: vec![],
            riots: vec![],
            tributes: vec![],
            unleashes: vec![],
            chosen_counters: vec![],
            no_choice: vec![],
            entered_with: vec![],
            attack_target: None,
            turning_face_up: None,
            becomes_chosen: false,
            copy_enters_tapped: false,
            copy_enters_with: vec![],
        });
        // Rule 603.6a: it entered with the rest of the batch, though its
        // entry completes once its choices are made.
        if let Some(batch) = &mut s.simultaneous_entries {
            batch.push(id);
        }
        return;
    }
    complete_entry(s, id);
}

/// Rule 614.12a: whether `obj` still has to make an "as this enters,
/// choose ..." choice of this kind. `life_paid` is the entering record's
/// answer to "pay life or enter tapped", if any.
fn enter_choice_unmade(
    s: &GameState,
    obj: &GameObject,
    kind: EnterChoiceKind,
    life_paid: Option<bool>,
) -> bool {
    match kind {
        EnterChoiceKind::CreatureType
        | EnterChoiceKind::BasicLandType
        | EnterChoiceKind::LandType
        | EnterChoiceKind::PlaneswalkerType => obj.chosen_creature_type.is_none(),
        EnterChoiceKind::CardType => obj.chosen_card_type.is_none(),
        EnterChoiceKind::Color => obj.chosen_color.is_none(),
        EnterChoiceKind::SecondColor => obj.second_chosen_color.is_none(),
        EnterChoiceKind::SecondBasicLandType => obj.second_chosen_type.is_none(),
        EnterChoiceKind::CardName
        | EnterChoiceKind::NonlandCardName
        | EnterChoiceKind::LandCardName
        | EnterChoiceKind::CreatureCardName
        | EnterChoiceKind::ArtifactCardName
        | EnterChoiceKind::NonbasicLandCardName
        | EnterChoiceKind::NotBasicLandCardName
        | EnterChoiceKind::NonartifactNonlandCardName
        | EnterChoiceKind::NoncreatureNonlandCardName => obj.chosen_name.is_none(),
        EnterChoiceKind::SecondCardName => obj.second_chosen_name.is_none(),
        EnterChoiceKind::AnchorWord => obj.chosen_anchor.is_none(),
        EnterChoiceKind::WordOfEachPlayer => next_to_choose_a_word(s, obj).is_some(),
        EnterChoiceKind::PayLifeOrEnterTapped(_) => life_paid.is_none(),
        EnterChoiceKind::PayAnyLife | EnterChoiceKind::PayLifeUpTo { .. } => {
            obj.life_paid_on_entry.is_none()
        }
        EnterChoiceKind::OddOrEven => obj.chosen_parity.is_none(),
        EnterChoiceKind::Direction => obj.chosen_direction.is_none(),
        EnterChoiceKind::Player | EnterChoiceKind::Opponent | EnterChoiceKind::SecretOpponent => {
            obj.chosen_player.is_none()
        }
        EnterChoiceKind::Number { .. } => obj.chosen_number.is_none(),
        // Made once the option is applied (the ability is then used up).
        EnterChoiceKind::Becomes { .. } => true,
        // Asked from `BeholdOrEntersTapped` and `Riot`, never through
        // `AsEntersChoose`.
        EnterChoiceKind::BeholdOrEnterTapped
        | EnterChoiceKind::MayEnterTapped
        | EnterChoiceKind::Riot
        | EnterChoiceKind::Tribute(_)
        | EnterChoiceKind::Unleash
        | EnterChoiceKind::Counter
        | EnterChoiceKind::AttackTarget => false,
    }
}

/// Rule 101.4: who's next, in APNAP order, to choose a word for `obj` ("as
/// this enters, each player chooses [word A] or [word B]").
fn next_to_choose_a_word(s: &GameState, obj: &GameObject) -> Option<PlayerId> {
    s.apnap_order()
        .into_iter()
        .find(|p| !obj.words_chosen.iter().any(|(who, _)| who == p))
}

/// The second half of entering the battlefield: replacement effects
/// (614.1c), then "enters" triggers (603.6a).
pub(crate) fn complete_entry(s: &mut GameState, id: ObjectId) {
    complete_entry_with(s, id, vec![], None, &[]);
}

/// Rules 614.12 / 614.12a: runs `f`, something done as `id` enters (before
/// it's on the battlefield), as things are then: neither `id` nor the
/// permanents entering with it (`entered_with`, or the open batch of
/// simultaneous entries) are on the battlefield yet. `id` itself can still
/// be read and changed.
fn before_it_enters(
    s: &mut GameState,
    id: ObjectId,
    entered_with: &[ObjectId],
    f: impl FnOnce(&mut GameState),
) {
    let mut mates = s.simultaneous_entries.clone().unwrap_or_default();
    mates.extend(entered_with);
    mates.retain(|m| *m != id && s.battlefield.contains(m));
    let held: Vec<_> = mates
        .iter()
        .filter_map(|m| Some((*m, s.objects.remove(m)?)))
        .collect();
    mates.push(id);
    without_on_battlefield(s, &mates, f);
    s.objects.extend(held);
}

/// Counters a permanent enters with: their kind, how many, and who puts them
/// (rule 122.6a; `None`: its controller).
type EnteringCounters = Vec<(CounterKind, u32, Option<PlayerId>)>;

/// `complete_entry` for a permanent whose "as this enters" choices have it
/// enter with these counters (riot, devour), which replacement effects on
/// counters then modify too (614.16). `entered_with`: what entered at the
/// same time, when it waited for its choices (`EnteringChoice`).
fn complete_entry_with(
    s: &mut GameState,
    id: ObjectId,
    counters: EnteringCounters,
    attack_target: Option<crate::object::AttackTarget>,
    entered_with: &[ObjectId],
) {
    if s.object(id).is_none() {
        return;
    }
    // Rules 310.9a / 310.12a: a battle with only one player who can be its
    // protector (an opponent, in a two-player game) gets that one.
    if let [only] = protector_choice(s, id)[..] {
        record_protector(s, id, only);
    }
    let mut mates = s.simultaneous_entries.clone().unwrap_or_default();
    mates.extend(entered_with);
    let own = characteristics_entering_with(s, id, &mates)
        .map(AbilityList::of)
        .unwrap_or_default();
    // Rules 614.1c / 110.2: "this permanent enters under the control of
    // [the chosen player]".
    let under = s.object(id).and_then(|o| {
        (o.face_down_as.is_none()
            && own.iter().any(|a| {
                matches!(
                    a,
                    Ability::Static(StaticAbility::EntersUnderChosenPlayersControl)
                )
            }))
        .then_some(o.chosen_player)
        .flatten()
    });
    if let Some(p) = under
        && let Some(o) = s.object_mut(id)
    {
        o.controller = p;
    }
    // Rule 614.1c: "as this enters, [effect]", from its own abilities
    // (614.12; 708.3: not a face-down permanent's).
    let actions: Vec<crate::effect::Effect> = s
        .object(id)
        .filter(|o| o.face_down_as.is_none())
        .map(|_| {
            own.iter()
                .filter_map(|a| match a {
                    Ability::Static(StaticAbility::AsEntersEffect { effect }) => {
                        Some((**effect).clone())
                    }
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    for effect in actions {
        let ctx = entering_context(s, id);
        before_it_enters(s, id, entered_with, |s| {
            crate::engine::resolve::execute(s, &effect, &ctx);
        });
    }
    if entered_with.is_empty() || s.simultaneous_entries.is_some() {
        apply_enters_replacements(s, id, counters, attack_target);
    } else {
        // Rule 614.12: what modifies how it enters is judged without the
        // permanents it entered with (`enters_modifiers`).
        s.simultaneous_entries = Some(entered_with.to_vec());
        apply_enters_replacements(s, id, counters, attack_target);
        s.simultaneous_entries = None;
    }
    if let Some(batch) = &mut s.simultaneous_entries {
        if !batch.contains(&id) {
            batch.push(id);
        }
        return;
    }
    waits_no_more(s, id, entered_with);
}

/// Rules 603.6a / 614.12a: `id` has all its "as this enters" choices made,
/// or doesn't enter. Once that's so of everything entering with it
/// (`entered_with`), all of it has entered, and each sees the rest enter as
/// what was chosen for it says ("whenever another creature you control of
/// the chosen type enters", or what it became a copy of).
pub(super) fn waits_no_more(s: &mut GameState, id: ObjectId, entered_with: &[ObjectId]) {
    let mut others_wait = false;
    for e in &mut s.entering {
        if entered_with.contains(&e.object) {
            // The order they'll have entered in.
            e.entered_with.retain(|o| *o != id);
            e.entered_with.push(id);
            others_wait = true;
        }
    }
    if !others_wait {
        let all = entered_with.iter().copied().chain([id]);
        let there: Vec<ObjectId> = all.filter(|o| s.battlefield.contains(o)).collect();
        enter_then_follow(s, &there);
    }
}

/// Fires `entered` for each of the permanents `batch`, which enter at the
/// same time, and follows the "instead [it enters], then [effect]"
/// replacements that apply to them (rule 614.1a,
/// `Instead::EventThenEffect`), judged as things were just before (614.12).
fn enter_then_follow(s: &mut GameState, batch: &[ObjectId]) {
    let mut follow: Vec<(crate::effect::Effect, crate::state::ResolutionContext)> = vec![];
    without_on_battlefield(s, batch, |s| {
        for (src, _, st) in
            replacement::static_replacements(s, None, |e| matches!(e, ProposedEvent::Enters { .. }))
        {
            let StaticAbility::Replace {
                event: ProposedEvent::Enters { what },
                instead: Instead::EventThenEffect(effect),
            } = st
            else {
                continue;
            };
            let by = Asker::new(src.controller, Some(src.id));
            for id in batch {
                if !crate::engine::targets::object_matches(s, &what, *id, by) {
                    continue;
                }
                let mut ctx = crate::state::ResolutionContext::new(src.controller, src.id);
                ctx.that_player = s.object(*id).and_then(|o| o.put_by);
                ctx.roles = crate::state::Roles::about(Target::Object(*id));
                follow.push(((*effect).clone(), ctx));
            }
        }
    });
    for id in batch {
        entered(s, *id);
    }
    for (effect, ctx) in follow {
        crate::engine::resolve::execute_after_event(s, &effect, &ctx);
        if stopped(s) {
            return;
        }
    }
}

/// Rules 603.6a / 614.12a: ends a batch of permanents entering the
/// battlefield simultaneously (`GameState::simultaneous_entries`): their
/// entry completes, each seeing the rest enter. If some still wait on an
/// "as this enters" choice, that's when the last of those is made
/// (`waits_no_more`), and each of them learns what enters with it (which
/// isn't on the battlefield yet, so not among its choices).
pub(crate) fn finish_simultaneous_entries(s: &mut GameState) {
    let mut batch = s.simultaneous_entries.take().unwrap_or_default();
    let waits = |s: &GameState, o: &ObjectId| s.entering.iter().any(|e| e.object == *o);
    batch.sort_by_key(|o| waits(s, o));
    if !batch.last().is_some_and(|o| waits(s, o)) {
        return enter_then_follow(s, &batch);
    }
    for e in s.entering.iter_mut().filter(|e| batch.contains(&e.object)) {
        e.entered_with = batch.iter().copied().filter(|o| *o != e.object).collect();
    }
}

/// What follows from having `id` enter tapped, when it's entering with "you
/// may have this enter tapped" (rules 614.1c, 614.12).
fn may_enter_tapped(s: &GameState, id: ObjectId) -> Option<crate::effect::Effect> {
    entry_abilities(s, id).iter().find_map(|a| match a {
        Ability::Static(StaticAbility::MayEnterTapped { then }) => Some((**then).clone()),
        _ => None,
    })
}

/// Rules 614.1c / 614.12: the context an "as this enters" effect of `id`
/// (a replacement effect of the permanent) runs in: its controller, and
/// what the spell it was cast as had: the kicker costs paid (702.33d,
/// 400.7d) and the X chosen (107.3m).
/// Rules 614.1c / 707.5: the "you may have this enter as a copy of [of]"
/// replacement `obj` has as it enters: printed, or under a condition judged
/// now ("Raid — If you attacked this turn, you may have this creature
/// enter as a copy ...", 614.12).
pub(super) fn entering_copy(
    s: &GameState,
    obj: &crate::object::GameObject,
) -> Option<(
    crate::target::ObjectFilter,
    crate::ability::CopyExceptions,
    Option<crate::effect::Effect>,
)> {
    copy_choice(s, obj, false)
}

/// The "enter as a copy" replacement of `obj` (rules 614.1c, 707.5), or,
/// with `turning_face_up`, only one that also applies as it's turned face
/// up (708.11, `StaticAbility::AlsoAsTurnedFaceUp`).
fn copy_choice(
    s: &GameState,
    obj: &crate::object::GameObject,
    turning_face_up: bool,
) -> Option<(
    crate::target::ObjectFilter,
    crate::ability::CopyExceptions,
    Option<crate::effect::Effect>,
)> {
    // Rule 708.11: what it will be face up; 614.12: what it would be on the
    // battlefield.
    let own = if turning_face_up {
        AbilityList::of(obj.card.clone())
    } else {
        entry_abilities(s, obj.id)
    };
    own.iter().find_map(|a| {
        let st = match a {
            Ability::Static(StaticAbility::AlsoAsTurnedFaceUp(inner)) => &**inner,
            _ if turning_face_up => return None,
            Ability::Static(StaticAbility::Conditional { condition, ability })
                if matches!(**ability, StaticAbility::EntersAsCopy { .. })
                    && condition_holds(
                        &entering::just_before(s, obj.id),
                        condition,
                        obj.controller,
                        Some(obj.id),
                        obj.kickers_paid() > 0,
                    ) =>
            {
                &**ability
            }
            Ability::Static(st) => st,
            _ => return None,
        };
        match st {
            StaticAbility::EntersAsCopy { of, except, then } => {
                Some((of.clone(), except.clone(), then.as_deref().cloned()))
            }
            _ => None,
        }
    })
}

fn entering_context(s: &GameState, id: ObjectId) -> crate::state::ResolutionContext {
    let obj = s.object(id);
    let controller = obj.map_or(PlayerId(0), |o| o.controller);
    let mut ctx = crate::state::ResolutionContext::new(controller, id);
    ctx.kicked = obj.map_or(0, |o| o.kickers_paid());
    ctx.x = obj.map_or(0, |o| o.x);
    ctx
}

/// Rule 603.6a: `id`'s entry is complete: fires `GameEvent::Entered`,
/// saying where from and whether it entered face down (708.3).
pub(crate) fn entered(s: &mut GameState, id: ObjectId) {
    next_time_entering_used_up(s, id);
    let (from, put_by, face_down, controller) =
        s.object(id).map_or((None, None, false, None), |o| {
            (o.entered_from, o.put_by, o.face_down, Some(o.controller))
        });
    // Rule 603.10: as it entered, for looking back later in the turn.
    let as_entered = s.object(id).and_then(|o| {
        Some(std::sync::Arc::new(
            crate::event::LastKnown::new(s.characteristics_arc(id)?, o.controller, o.card.is_token)
                .owned_by(o.owner),
        ))
    });
    triggers::fire(
        s,
        GameEvent::Entered {
            object: id,
            from,
            put_by,
            face_down,
            controller,
            as_entered,
        },
    );
    // Rule 709.5h: a door unlocked as it entered.
    crate::mechanics::room::entered(s, id);
}

/// How a permanent is entering the battlefield, as replacement effects
/// modify it (rule 614.1c-d).
#[derive(Clone)]
struct Entering {
    tapped: bool,
    /// The counters it enters with. They're put on it at once (rule 122.6),
    /// so each kind is here once, whatever has it enter with them, and
    /// again only for those another player puts (122.6a: tribute's opponent,
    /// 702.104a).
    counters: EnteringCounters,
    /// Rule 723.3a: "enters prepared".
    prepared: bool,
    /// Rule 508.4: "enters tapped and attacking".
    attacking: bool,
    /// Rule 614.1c: "enters as [characteristics]".
    becomes: Vec<crate::effect::CharacteristicChanges>,
}

impl Entering {
    /// How many counters of each kind it enters with, whatever the order
    /// they were added in.
    fn counter_totals(&self) -> std::collections::BTreeMap<&CounterKind, u32> {
        let mut totals = std::collections::BTreeMap::new();
        for (kind, n, _) in &self.counters {
            *totals.entry(kind).or_insert(0) += n;
        }
        totals.retain(|_, n| *n > 0);
        totals
    }

    /// It enters with these counters too (rule 614.1c).
    fn add_counters(&mut self, kind: CounterKind, n: u32, by: Option<PlayerId>) {
        let same = |(k, _, p): &&mut (CounterKind, u32, Option<PlayerId>)| *k == kind && *p == by;
        match self.counters.iter_mut().find(same) {
            Some((_, all, _)) => *all += n,
            None => self.counters.push((kind, n, by)),
        }
    }

    /// Rules 614.5 / 614.16: an effect that changes how many counters are
    /// put on it (those of `kind`, or of every kind) changes the number of
    /// each kind once, however many effects have it enter with them, and
    /// none of a kind it wouldn't enter with. Rule 122.6a: only those put by
    /// a player `putter` accepts (`None`: by the permanent's controller).
    fn modify_counters(
        &mut self,
        kind: Option<&CounterKind>,
        instead: &Instead,
        putter: impl Fn(Option<PlayerId>) -> bool,
    ) {
        for i in 0..self.counters.len() {
            let (this, _, by) = self.counters[i].clone();
            let changed = |c: &(CounterKind, u32, Option<PlayerId>)| c.0 == this && putter(c.2);
            if kind.is_some_and(|k| *k != this)
                || !putter(by)
                || self.counters[..i].iter().any(changed)
            {
                continue;
            }
            let all: u32 = self
                .counters
                .iter()
                .filter(|c| changed(c))
                .map(|c| c.1)
                .sum();
            if all == 0 {
                continue;
            }
            let mut left = crate::engine::resolve::modified_counter_count(all, instead);
            for (_, n, _) in self.counters.iter_mut().filter(|c| changed(c)) {
                *n = left.min(*n);
                left -= *n;
            }
            self.counters[i].1 += left;
        }
    }
}

/// Two ways of entering are the same outcome when they have the same
/// status and counters (rule 616.1e: whether an order matters).
impl PartialEq for Entering {
    fn eq(&self, other: &Self) -> bool {
        self.tapped == other.tapped
            && self.prepared == other.prepared
            && self.attacking == other.attacking
            && self.becomes == other.becomes
            && self.counter_totals() == other.counter_totals()
    }
}

/// A replacement effect that modifies how a permanent enters.
#[allow(clippy::large_enum_variant)]
enum EnterModifier {
    /// "[Objects] enter tapped" (614.1d).
    Tapped,
    /// "[Objects] enter untapped" (614.1c).
    Untapped,
    /// "Enters with N [kind] counters" (614.1c), including a
    /// planeswalker's loyalty (306.5b), one effect's of several kinds too.
    Counters(Vec<(CounterKind, u32)>),
    /// "Twice that many of those counters instead" / "that many plus N"
    /// (614.1a, 614.16), for counters of a kind (or any kind) that such a
    /// player, relative to the effect's controller, puts on it (122.6a).
    ModifyCounters(
        Option<CounterKind>,
        Instead,
        (crate::ability::Who, PlayerId),
    ),
    /// "Enters prepared" (723.3a).
    Prepared,
    /// "Enters tapped and attacking" (508.4, 614.1c).
    TappedAndAttacking,
    /// "Enters as [characteristics]" (614.1c).
    Becomes(crate::effect::CharacteristicChanges),
}

/// Rules 614.1c-d and 614.12: "enters tapped" / "enters with counters"
/// replacement effects, from the permanent's own static abilities (rule
/// 113.6h: they function as it enters) and from
/// other permanents' ("[filter] enter tapped", "each other Angel enters with
/// an additional counter"), applied as it enters, before "enters" triggers,
/// in the order of rule 616.1. Which apply is checked against the permanent
/// as it exists on the battlefield (614.12).
fn apply_enters_replacements(
    s: &mut GameState,
    id: ObjectId,
    counters: EnteringCounters,
    attack_target: Option<crate::object::AttackTarget>,
) {
    let Some(controller) = s.object(id).map(|o| o.controller) else {
        return;
    };
    // Rule 110.5b: untapped unless the instruction (or an "as this
    // enters" choice already made, 614.12) says tapped; replacement
    // effects modify that (614.1c).
    let tapped = s
        .object(id)
        .is_some_and(|o| o.tapped || o.put_onto_battlefield_tapped);
    // Rule 122.6a: the counters the instruction gives it as it enters.
    let given = s
        .object_mut(id)
        .map(|o| std::mem::take(&mut o.put_onto_battlefield_with))
        .unwrap_or_default();
    // Rules 614.1c / 614.12: "if a [filter] enters this way": judged on
    // the permanent as it exists on the battlefield.
    let given_if = s
        .object_mut(id)
        .map(|o| std::mem::take(&mut o.put_onto_battlefield_with_if))
        .unwrap_or_default();
    let given_if: Vec<(CounterKind, u32)> = given_if
        .into_iter()
        .filter(|(filter, _, _)| {
            crate::engine::targets::object_matches(s, filter, id, Asker::new(controller, None))
        })
        .map(|(_, counter, n)| (counter, n))
        .collect();
    // Rules 614.1c / 122.6: "that creature enters with that many
    // additional +1/+1 counters" for mana paid as it was cast.
    let paid = crate::engine::casting::counters_for_mana_paid(s, id);
    let mut entering = Entering {
        tapped,
        counters: vec![],
        prepared: false,
        attacking: false,
        becomes: vec![],
    };
    let given = given.into_iter().chain(given_if).chain(paid);
    for (kind, n, by) in given.map(|(kind, n)| (kind, n, None)).chain(counters) {
        entering.add_counters(kind, n, by.filter(|p| *p != controller));
    }
    replacement::apply_all(
        s,
        &mut entering,
        controller,
        Target::Object(id),
        |s, _| msg!("replacement-event-enters", card = s.name_arg(id)),
        |s, entering| enters_modifiers(s, id, entering),
        |_, entering, modifier| match modifier {
            EnterModifier::Tapped => entering.tapped = true,
            EnterModifier::Untapped => entering.tapped = false,
            EnterModifier::Counters(counters) => {
                for (kind, n) in counters {
                    entering.add_counters(kind, n, None);
                }
            }
            EnterModifier::ModifyCounters(kind, instead, (who, you)) => {
                entering.modify_counters(kind.as_ref(), &instead, |by| {
                    GameState::who_ok(who, by.unwrap_or(controller), you)
                })
            }
            EnterModifier::Prepared => entering.prepared = true,
            EnterModifier::TappedAndAttacking => {
                entering.tapped = true;
                entering.attacking = true;
            }
            EnterModifier::Becomes(changes) => entering.becomes.push(changes),
        },
    );
    // Rules 614.1c / 611.2e: what it enters as, from the moment it enters,
    // for as long as it stays on the battlefield (400.7).
    for changes in std::mem::take(&mut entering.becomes) {
        let timestamp = s.next_timestamp;
        s.next_timestamp += 1;
        s.continuous_effects.push(crate::state::ContinuousEffect {
            origin: None,
            kind: ContinuousEffectKind::Characteristics(changes),
            affected: vec![id],
            duration: Duration::Permanent,
            timestamp,
            key: None,
        });
    }
    // Rules 723.3a / 723.3c: it enters with the prepared designation, its
    // prepare spell's copy created in exile.
    if entering.prepared {
        crate::mechanics::prepare::become_prepared(s, id);
    }
    if let Some(o) = s.object_mut(id) {
        o.tapped = entering.tapped;
        o.put_onto_battlefield_tapped = false;
        o.put_onto_battlefield_enchanting = None;
    }
    // Rules 508.4 / 508.4e: entering attacking by a replacement effect: what
    // it attacks is what another effect putting it there attacking
    // specifies, else its controller's choice as it entered (the only
    // option, when there's one).
    if entering.attacking
        && s.entering_attacking.is_none()
        && s.object(id).is_some_and(|o| o.enters_attacking.is_none())
    {
        let target = attack_target.or_else(|| {
            let controller = s.object(id)?.controller;
            crate::engine::resolve::attack_options(s, controller)
                .first()
                .copied()
        });
        if let Some(target) = target
            && let Some(o) = s.object_mut(id)
        {
            o.enters_attacking = Some(target);
        }
    }
    enter_attacking(s, id);
    // Rule 113.6i: "can't have counters put on it" works as it enters.
    let mut put = entering.counters;
    put.retain(|(counter, n, _)| *n > 0 && !s.cant_have_counters(id, counter));
    for (counter, n, put_by) in put {
        let total = s
            .object_mut(id)
            .unwrap()
            .counters
            .entry(counter.clone())
            .or_insert(0);
        *total += n;
        let total = *total;
        // Rule 122.6: "enters with" counters count as being put on it;
        // 122.6a: by its controller, unless another player puts them
        // (702.104a: tribute's opponent).
        let controller = s.object(id).unwrap().controller;
        triggers::fire(
            s,
            GameEvent::CountersPut {
                object: id,
                counter,
                count: n,
                by: put_by.unwrap_or(controller),
                total,
                controller: Some(controller),
            },
        );
    }
}

/// Rules 506.3a / 508.4: a permanent put onto the battlefield attacking
/// enters attacking, as part of the event that puts it there (603.6a:
/// "whenever a creature enters attacking" sees it): a sneak spell
/// (702.190b) or ninjutsu (702.49c) enters tapped and attacking the same
/// player or planeswalker as the creature it replaced; a permanent an
/// instruction puts onto the battlefield attacking (`entering_attacking`)
/// attacks what the effect says, or what its controller chooses (508.4:
/// as it enters; with more than one choice, it enters attacking the first
/// and the choice is asked right after the instruction). It is attacking
/// only if it's a creature (506.3a), not a battle (506.3f), there's a
/// combat, its controller is the attacking player (506.3b) and what it
/// would attack is still there (508.4a); it was never declared as an
/// attacker (508.4: "attacks" abilities don't trigger). Rule 508.4d: in
/// the declare blockers step or later it's unblocked.
fn enter_attacking(s: &mut GameState, id: ObjectId) {
    let (target, tap) = match s.object_mut(id).and_then(|o| o.enters_attacking.take()) {
        Some(target) => (target, true),
        None => {
            let Some(entering) = &s.entering_attacking else {
                return;
            };
            let (specified, of) = (entering.target, entering.of);
            let Some(controller) = s.object(id).map(|o| o.controller) else {
                return;
            };
            match specified {
                Some(target) => (target, false),
                None => {
                    let options = crate::engine::resolve::attack_options_of(s, controller, of);
                    let Some(first) = options.first().copied() else {
                        return;
                    };
                    if options.len() > 1
                        && can_be_attacking(s, id)
                        && let Some(e) = &mut s.entering_attacking
                    {
                        e.to_choose.push(id);
                    }
                    (first, false)
                }
            }
        }
    };
    if tap {
        s.object_mut(id).unwrap().tapped = true;
    }
    if attack_target_still_there(s, id, target) && can_be_attacking(s, id) {
        if let Some(o) = s.object_mut(id) {
            o.attacking = Some(target);
            o.blocked = false;
        }
        s.turn.had_attackers = true;
        s.log(msg!("log-enters-attacking", card = s.name_arg(id)));
    }
}

/// Rules 506.3a-b / 506.3f: whether the permanent `id` can be an attacking
/// creature now: a creature, not a battle, controlled by the attacking
/// player during combat.
fn can_be_attacking(s: &GameState, id: ObjectId) -> bool {
    use crate::turn::Step;
    let in_combat = crate::lookups::step_now(s, |now| {
        matches!(
            now,
            Step::DeclareAttackers
                | Step::DeclareBlockers
                | Step::FirstStrikeCombatDamage
                | Step::CombatDamage
                | Step::EndOfCombat
        )
    });
    let battle = s
        .characteristics_arc(id)
        .is_some_and(|c| c.has_type(crate::card::CardType::Battle));
    in_combat
        && s.is_creature(id)
        && !battle
        && s.object(id)
            .is_some_and(|o| o.controller == s.turn.active_player)
}

/// Rule 508.4: the things `id` could attack, when it's about to enter
/// attacking by a replacement effect (`EnterModifier::TappedAndAttacking`)
/// with more than one to choose from and no other effect specifying it
/// (508.4e): its controller chooses as it enters.
pub(crate) fn attack_choice(
    s: &GameState,
    id: ObjectId,
) -> Option<Vec<crate::object::AttackTarget>> {
    let o = s.object(id)?;
    if o.enters_attacking.is_some() || s.entering_attacking.is_some() || !can_be_attacking(s, id) {
        return None;
    }
    let options = crate::engine::resolve::attack_options(s, o.controller);
    if options.len() < 2 {
        return None;
    }
    let entering = Entering {
        tapped: o.tapped,
        counters: vec![],
        prepared: false,
        attacking: false,
        becomes: vec![],
    };
    enters_modifiers(s, id, &entering)
        .iter()
        .any(|m| matches!(m.kind, EnterModifier::TappedAndAttacking))
        .then_some(options)
}

/// Rules 508.4a-b: whether `id` could enter attacking `target`: that player
/// is still in the game, or that planeswalker still on the battlefield and
/// controlled by another player.
pub(crate) fn attack_target_still_there(
    s: &GameState,
    id: ObjectId,
    target: crate::object::AttackTarget,
) -> bool {
    match target {
        crate::object::AttackTarget::Player(p) => s.player(p).in_game(),
        crate::object::AttackTarget::Planeswalker(pw) => s.object(pw).is_some_and(|o| {
            o.is_on_battlefield() && s.object(id).is_some_and(|me| me.controller != o.controller)
        }),
        // Rule 508.4a: a battle still protected by a defending player.
        crate::object::AttackTarget::Battle(b) => s
            .object(id)
            .is_some_and(|me| crate::mechanics::battle::attackable_by(s, b, me.controller)),
        crate::object::AttackTarget::Nothing { .. } => false,
    }
}

/// The permanents a static ability has enter in some way, or with other
/// counters (rules 614.1c, 614.16).
fn modifies_entering_of(st: &StaticAbility) -> Option<&ObjectFilter> {
    match st {
        StaticAbility::EntersTapped { filter }
        | StaticAbility::EntersUntapped { filter }
        | StaticAbility::EntersPrepared { filter }
        | StaticAbility::EntersTappedAndAttacking { filter }
        | StaticAbility::EntersWithCounters { filter, .. }
        | StaticAbility::EntersWithCountersOfKinds { filter, .. }
        | StaticAbility::EntersWithEachKindOfCounter { filter }
        | StaticAbility::EntersAs { filter, .. }
        | StaticAbility::Replace {
            event:
                ProposedEvent::Enters { what: filter } | ProposedEvent::CountersPut { on: filter, .. },
            ..
        } => Some(filter),
        _ => None,
    }
}

/// The replacement effects that would modify how `id` enters.
fn enters_modifiers(
    s: &GameState,
    id: ObjectId,
    entering: &Entering,
) -> Vec<Applicable<EnterModifier>> {
    let entry = AsItEnters::of(s, id);
    let s = entry.there();
    let Some(obj) = s.object(id) else {
        return vec![];
    };
    let mut out = vec![];
    // Rule 306.5b: a planeswalker enters with loyalty counters equal to its
    // printed loyalty (306.5a); 306.5c: that is then its loyalty.
    // Rule 708.3: not a face-down permanent (it has no loyalty).
    if let Some(loyalty) = obj.card.loyalty.filter(|_| obj.face_down_as.is_none())
        && loyalty > 0
    {
        out.push(Applicable {
            id: EffectId::Loyalty(id),
            timestamp: obj.timestamp,
            label: msg!("replacement-label-loyalty", card = obj.name_arg()),
            kind: EnterModifier::Counters(vec![(CounterKind::Loyalty, loyalty)]),
            side_effects: false,
        });
    }
    // Rule 614.1c: counters a permanent of its kind intrinsically enters
    // with (a Saga's lore counter, 715.3a), judged by its characteristics
    // as it would exist on the battlefield (614.12).
    if let Some(chars) = s.characteristics_arc(id) {
        for (i, (counter, n)) in crate::mechanics::intrinsic_entering_counters(obj, &chars)
            .into_iter()
            .enumerate()
        {
            out.push(Applicable {
                id: EffectId::IntrinsicCounters(id, i),
                timestamp: obj.timestamp,
                label: msg!(
                    "replacement-label-intrinsic-counters",
                    card = obj.name_arg(),
                    counter = crate::engine::log::counter(&counter)
                ),
                kind: EnterModifier::Counters(vec![(counter, n)]),
                side_effects: false,
            });
        }
        // Rules 614.1c / 113.6h: its own keywords that change how many
        // counters it enters with (compleated, 702.150a), once it would
        // enter with them (616.2).
        for (index, counter, instead) in crate::mechanics::own_entering_counter_modifications(
            obj,
            &chars,
            &entering.counter_totals(),
        ) {
            out.push(Applicable::of_static(
                obj,
                index,
                EnterModifier::ModifyCounters(
                    Some(counter),
                    instead,
                    (crate::ability::Who::Any, obj.controller),
                ),
            ));
        }
    }
    // Rules 614.1c / 400.7i: the effect that let this land be played says
    // it enters tapped.
    if obj.played_enters_tapped {
        out.push(Applicable {
            id: EffectId::PlayedTapped(id),
            timestamp: obj.timestamp,
            label: msg!("replacement-label-played-enters-tapped"),
            kind: EnterModifier::Tapped,
            side_effects: false,
        });
    }
    // "Enters with X counters, where X is ..." (614.1c, 608.2h): counted for
    // the entering object ("for each mana from a Treasure spent to cast
    // them": `Affected`). A card entering from a graveyard is still among
    // "creature cards in your graveyard".
    let counters = |kind: CounterKind, count: &crate::effect::Amount, src: &GameObject| {
        let n = match count {
            crate::effect::Amount::Fixed(n) => *n,
            _ => entry.before().evaluate_amount_affecting(
                count,
                src.controller,
                Some(src.id),
                Some(id),
            ),
        };
        (n > 0).then(|| EnterModifier::Counters(vec![(kind, n as u32)]))
    };
    for (src, index, st) in entry.changed_by(modifies_entering_of) {
        let holds = |condition: Option<&crate::Condition>| {
            condition.is_none_or(|c| {
                condition_holds(entry.before(), c, src.controller, Some(src.id), src.kicked)
            })
        };
        let kind = match st {
            StaticAbility::EntersTapped { .. } => Some(EnterModifier::Tapped),
            // Rule 614.1c: "[filter] enter untapped".
            StaticAbility::EntersUntapped { .. } => Some(EnterModifier::Untapped),
            // Rules 614.1c / 723.3a: "this creature enters prepared".
            StaticAbility::EntersPrepared { .. } => {
                (!entering.prepared).then_some(EnterModifier::Prepared)
            }
            // Rules 614.1c / 508.4: "[filter] enter tapped and attacking".
            StaticAbility::EntersTappedAndAttacking { .. } => {
                (!entering.attacking).then_some(EnterModifier::TappedAndAttacking)
            }
            // Rule 614.1c: "[filter] enter as [characteristics]".
            StaticAbility::EntersAs { changes, .. } => Some(EnterModifier::Becomes(changes)),
            StaticAbility::EntersWithCounters {
                counter,
                count,
                condition,
                ..
            } => holds(condition.as_ref())
                .then(|| counters(counter, &count, src))
                .flatten(),
            StaticAbility::EntersWithCountersOfKinds {
                counters,
                condition,
                ..
            } => holds(condition.as_ref()).then_some(EnterModifier::Counters(counters)),
            // Rule 614.1c: "for each kind of counter on this, [filter] enter
            // with a counter of that kind".
            StaticAbility::EntersWithEachKindOfCounter { .. } => {
                let kinds = src.counters.iter().filter(|(_, n)| **n > 0);
                let one_each: Vec<_> = kinds.map(|(kind, _)| (kind.clone(), 1)).collect();
                (!one_each.is_empty()).then_some(EnterModifier::Counters(one_each))
            }
            // Rule 614.1c: "[it] enters with N additional counters", as a
            // replacement effect a player has (the next time only, or this
            // turn); `next_time_entering_used_up` ends it once they've entered.
            StaticAbility::Replace {
                event: ProposedEvent::Enters { .. },
                instead,
            } => entering_counters_instead(&instead)
                .and_then(|(counter, count)| counters(counter.clone(), count, src)),
            // Rules 614.16 / 616.2: once another replacement effect has it
            // entering with counters, "if an effect would put one or more
            // counters on [it], it puts twice that many instead" applies.
            // Rule 122.6a: its controller puts the counters it enters with,
            // unless another player does (702.104a: tribute).
            StaticAbility::Replace {
                event: ProposedEvent::CountersPut { counter, by, .. },
                instead: instead @ (Instead::Double | Instead::Half { .. } | Instead::Plus(_)),
            } => entering
                .counters
                .iter()
                .any(|(k, n, putter)| {
                    *n > 0
                        && counter.as_ref().is_none_or(|c| c == k)
                        && GameState::who_ok(by, putter.unwrap_or(obj.controller), src.controller)
                })
                .then(|| {
                    let instead = instead.evaluated(entry.before(), src.controller, src.id);
                    EnterModifier::ModifyCounters(counter, instead, (by, src.controller))
                }),
            _ => None,
        };
        out.extend(kind.map(|kind| Applicable::of_static(src, index, kind)));
    }
    out
}

/// Rule 614.1c: the counters an "enters with N additional counters"
/// replacement adds, alone or "the next time" (611.2a).
fn entering_counters_instead(instead: &Instead) -> Option<(&CounterKind, &crate::effect::Amount)> {
    match instead {
        Instead::EntersWithCounters { counter, count } => Some((counter, count)),
        Instead::NextTimeOnly(inner) => match &**inner {
            Instead::EntersWithCounters { counter, count } => Some((counter, count)),
            _ => None,
        },
        _ => None,
    }
}

/// Rules 614.1c / 707.5: a replacement given by a resolving effect makes
/// `id` enter as a copy of the object it names (`Instead::EnterAsCopyOf`),
/// as that object is or last existed (707.2).
fn enters_as_copy_of_named(s: &mut GameState, id: ObjectId) {
    let named: Vec<ObjectId> =
        replacement::static_replacements(s, None, |e| matches!(e, ProposedEvent::Enters { .. }))
            .into_iter()
            .filter_map(|(src, _, st)| match st {
                StaticAbility::Replace {
                    event: ProposedEvent::Enters { what },
                    instead,
                } if crate::engine::targets::object_matches(
                    s,
                    &what,
                    id,
                    Asker::new(src.controller, Some(src.id)),
                ) =>
                {
                    match instead {
                        Instead::EnterAsCopyOf(f) => Some((f, src)),
                        Instead::NextTimeOnly(inner) => match *inner {
                            Instead::EnterAsCopyOf(f) => Some((f, src)),
                            _ => None,
                        },
                        _ => None,
                    }
                }
                _ => None,
            })
            .flat_map(|(f, src)| {
                // Bound as a resolving effect created it ("the chosen
                // creature": `ObjectIn`), copied as it is or last existed; a
                // permanent's own static names its object relative to itself
                // ("this creature", "enchanted creature"), on the battlefield.
                let named: Vec<ObjectId> = f
                    .all
                    .iter()
                    .filter_map(|p| match p {
                        crate::target::Predicate::ObjectIn(ids) => Some(ids.clone()),
                        _ => None,
                    })
                    .flatten()
                    .collect();
                if !named.is_empty() {
                    return named;
                }
                crate::engine::targets::matching_objects(
                    s,
                    &f,
                    Asker::new(src.controller, Some(src.id)),
                )
                .into_iter()
                .filter(|o| *o != id)
                .take(1)
                .collect()
            })
            .collect();
    // Rule 616.1e: the last one applied decides (applied in timestamp order).
    let Some(chosen) = named.last().copied() else {
        return;
    };
    let Some(mut card) = s
        .last_known_object(chosen)
        .map(|o| o.copiable_values().face_copy())
    else {
        return;
    };
    let Some(obj) = s.object(id) else { return };
    let own = obj
        .original_card
        .clone()
        .unwrap_or_else(|| obj.card.clone());
    card.is_token = own.is_token;
    s.log(msg!(
        "log-enters-as-copy",
        card = Arg::name(own.name.clone()),
        copied = s.name_arg(chosen)
    ));
    let obj = s.object_mut(id).expect("checked");
    obj.card = card.into();
    obj.original_card = Some(own);
    obj.set_half();
}

/// Rules 611.2a / 614.1c: "the next time one or more [permanents] enter,
/// each enters with ...": once a permanent it applied to has entered (with
/// the others entering in the same event, which it applied to as well), the
/// abilities granted with it end.
fn next_time_entering_used_up(s: &mut GameState, id: ObjectId) {
    if !s
        .continuous_effects
        .iter()
        .any(|e| matches!(e.kind, ContinuousEffectKind::PlayerAbilities { .. }))
    {
        return;
    }
    let used: Vec<ObjectId> = replacement::static_replacements(s, None, |e| matches!(e, ProposedEvent::Enters { .. }))
        .into_iter()
        .filter(|(src, _, st)| {
            matches!(st, StaticAbility::Replace {
                event: ProposedEvent::Enters { what },
                instead: Instead::NextTimeOnly(inner),
            } if matches!(**inner, Instead::EntersWithCounters { .. } | Instead::EnterAsCopyOf(_))
                && crate::engine::targets::object_matches(s, what, id, Asker::new(src.controller, Some(src.id))))
        })
        .map(|(src, _, _)| src.id)
        .collect();
    for source in used {
        end_granted_player_abilities(s, source);
    }
}

/// Rule 614.12: the abilities the entering permanent `id` has as it would
/// exist on the battlefield, with the effects that are there already (a
/// nonbasic land under Blood Moon has none of its own).
pub(crate) fn entry_abilities(s: &GameState, id: ObjectId) -> AbilityList {
    entry_characteristics(s, id)
        .map(AbilityList::of)
        .unwrap_or_default()
}

/// Rule 614.12: the characteristics it has so (`entry_abilities`).
pub(crate) fn entry_characteristics(
    s: &GameState,
    id: ObjectId,
) -> Option<std::sync::Arc<CardDefinition>> {
    characteristics_entering_with(s, id, &entering::entering_with(s, id))
}

/// `entry_characteristics`, `mates` entering at the same time.
fn characteristics_entering_with(
    s: &GameState,
    id: ObjectId,
    mates: &[ObjectId],
) -> Option<std::sync::Arc<CardDefinition>> {
    // Only a static ability of a mate could make a difference.
    let changes = |m: &ObjectId| {
        s.object(*m).is_some_and(|o| {
            o.card
                .abilities
                .iter()
                .any(|a| matches!(a, Ability::Static(_)))
        })
    };
    if !mates.iter().any(changes) {
        return s.characteristics_arc(id);
    }
    entering::with_it_there(s, id, mates).characteristics_arc(id)
}

/// Rules 614.1c / 614.12: the kinds of counter still to choose for the
/// entering permanent's "enters with your choice of" abilities, given those
/// `chosen` so far: none once it has as many as they ask for (each
/// ability's kinds different from the others chosen).
pub(crate) fn counter_choices_left(
    s: &GameState,
    id: ObjectId,
    chosen: &[crate::object::CounterKind],
) -> Vec<crate::object::CounterKind> {
    let mut wanted = 0usize;
    let mut may_repeat = false;
    let mut options: Vec<crate::object::CounterKind> = vec![];
    let you = s.object(id).map_or(PlayerId(0), |o| o.controller);
    for a in &entry_abilities(s, id) {
        if let Ability::Static(StaticAbility::EntersWithCounterChoice {
            options: o,
            count,
            repeats,
        }) = a
        {
            wanted += entering::counted_before(s, id, count, you) as usize;
            may_repeat |= repeats;
            for k in o {
                if !options.contains(k) {
                    options.push(k.clone());
                }
            }
        }
    }
    if chosen.len() >= wanted {
        return vec![];
    }
    options.retain(|k| may_repeat || !chosen.contains(k));
    options
}

/// Rule 614.12a: the permanents entering the battlefield make their "as
/// this enters" choices, and have then entered.
pub(crate) fn finish_entering(s: &mut GameState) {
    while !s.entering.is_empty() {
        ask_enter_choice(s);
        if !decide(s) {
            return;
        }
    }
}

/// What the entering (or becoming attached) permanent `id` calls what
/// `player` chooses for it, for the question's words; X is the spell's
/// (rule 107.3m).
pub(crate) fn wanted_for(
    s: &GameState,
    id: ObjectId,
    player: PlayerId,
    filter: &ObjectFilter,
) -> Option<crate::state::Wanted> {
    let mut ctx = crate::state::ResolutionContext::new(player, id);
    ctx.x = s.object(id).map_or(0, |o| o.x);
    ctx.wanted(s, filter, player)
}

/// Rule 614.12a: if a permanent is waiting on an "as this enters" choice,
/// makes that decision pending (or, first, which opponent's hand to look
/// at). Returns whether a decision was set.
fn ask_enter_choice(s: &mut GameState) -> bool {
    let Some(entering) = s.entering.first().cloned() else {
        return false;
    };
    let Some(obj) = s.object(entering.object) else {
        s.entering.remove(0);
        waits_no_more(s, entering.object, &entering.entered_with);
        return false;
    };
    let player = obj.controller;
    // Rule 708.11: a permanent being turned face up makes only its "as
    // this is turned face up" choices.
    if let Some(by) = entering.turning_face_up {
        return ask_face_up_choice(s, &entering, by);
    }
    // Rules 614.1c / 707.5-707.6: entering as a copy comes first (616.1c:
    // a replacement effect making it a copy is applied before others), so
    // the copied values' own "as this enters" choices are made afterward.
    if !entering.copy_decided {
        let copy_filter = entering_copy(s, obj).map(|(of, _, _)| of);
        if let Some(of) = copy_filter {
            // Rule 614.12a: chosen as it enters, so not among permanents
            // entering with it.
            let candidates: Vec<ObjectId> = crate::engine::targets::matching_objects(
                s,
                &of,
                Asker::new(player, Some(entering.object)),
            )
            .into_iter()
            .filter(|c| *c != entering.object && !entering.entered_with.contains(c))
            .collect();
            if !candidates.is_empty() {
                s.pending = Some(crate::state::Decision::EnterAsCopy {
                    player,
                    object: entering.object,
                    candidates,
                    wanted: wanted_for(s, entering.object, player, &of),
                });
                return true;
            }
        }
        s.entering[0].copy_decided = true;
    }
    // Rule 303.4f: what the Aura (or what became a copy of one, 707.6)
    // enchants is chosen as it enters. With a single legal choice there is
    // nothing to decide.
    if entering.choose_enchanted {
        if s.object(entering.object)
            .is_some_and(|o| o.card.enchant_player().is_some())
        {
            let players = player_candidates(s, entering.object, player);
            crate::engine::resolve::attach_to_a_player(s, entering.object, player, &players);
            if s.pending.is_some() {
                return true;
            }
        } else {
            let candidates = enchant_candidates(s, entering.object, player, &entering.entered_with);
            match candidates.as_slice() {
                [] => {}
                [only] => attach_entering_aura(s, entering.object, *only),
                _ => {
                    s.pending = Some(crate::state::Decision::ChooseEnchanted {
                        player,
                        object: entering.object,
                        candidates,
                    });
                    return true;
                }
            }
        }
        // Rule 303.4g: with nothing to enchant, a copy of an Aura stays
        // where it was, goes from the stack to the graveyard, or, as a
        // token, isn't created. (Any other Aura was found something before
        // it moved.)
        if entering.copy_decided
            && s.object(entering.object)
                .is_some_and(|o| o.attached_to.is_none() && o.attached_to_player.is_none())
        {
            s.log(msg!("log-doesnt-enter", card = s.name_arg(entering.object)));
            s.pending_triggers.retain(|t| t.source != entering.object);
            never_entered(s, entering.object, InsteadOfEntering::Stays);
            return ask_enter_choice(s);
        }
        s.entering[0].choose_enchanted = false;
    }
    // Rule 614.1a: "if this would enter, [do this] instead. If you do, put
    // it onto the battlefield."
    if !entering.may_enter {
        use crate::mechanics::enters_only_if::{Entry, ask};
        match ask(s, &entering) {
            Entry::Asked => return true,
            Entry::TurnedAway => return ask_enter_choice(s),
            Entry::Enters => {}
        }
    }
    let Some(obj) = s.object(entering.object) else {
        return false;
    };
    // Rule 614.12a: "as this enters, choose a [object]".
    if !entering.object_chosen {
        let own = entry_abilities(s, obj.id);
        let filter = own.iter().find_map(|a| match a {
            Ability::Static(StaticAbility::AsEntersChooseObject {
                filter,
                optional,
                count,
                any_number,
                ..
            }) => Some((filter.clone(), *optional, (*count).max(1), *any_number)),
            _ => None,
        });
        if let Some((filter, optional, count, any_number)) = filter {
            // Rule 614.12a: chosen as it enters, so not among permanents
            // entering with it (they aren't on the battlefield yet), but
            // among them where they still are: one entering from the zone
            // the choice is from (Arsenal Thresher's ruling: an artifact
            // entering from your hand with it may be revealed).
            let mut candidates: Vec<ObjectId> = crate::engine::targets::matching_objects(
                s,
                &filter,
                Asker::new(player, Some(entering.object)),
            )
            .into_iter()
            .filter(|c| *c != entering.object && !entering.entered_with.contains(c))
            .collect();
            if filter.zone != crate::target::FilterZone::Battlefield {
                candidates.extend(entering.entered_with.iter().copied().filter(|m| {
                    s.object(*m).is_some_and(|o| {
                        o.entered_from
                            .is_some_and(|z| crate::engine::targets::zone_ok(filter.zone, z))
                    }) && crate::engine::targets::matches_ignoring_zone(
                        s,
                        &filter,
                        *m,
                        Asker::new(player, Some(entering.object)),
                    )
                }));
            }
            // With fewer candidates than it names, none can be chosen;
            // 107.1c: "any number" is up to all of them.
            let count = if any_number {
                candidates.len() as u32
            } else {
                count
            };
            if candidates.len() >= count as usize && count > 0 {
                s.pending = Some(crate::state::Decision::EnterChooseObject {
                    player,
                    object: entering.object,
                    candidates,
                    optional: optional || any_number,
                    count,
                    any_number,
                    becoming_attached: false,
                    wanted: wanted_for(s, entering.object, player, &filter),
                });
                return true;
            }
        }
        s.entering[0].object_chosen = true;
    }
    let Some(obj) = s.object(entering.object) else {
        return false;
    };
    // Rule 614.13: "as this enters, exile any number of [cards]". 614.13a:
    // the permanent itself (already on the battlefield here, as is anything
    // entering with it) can't be chosen.
    if !entering.exile_decided {
        let own = entry_abilities(s, obj.id);
        let exile = own.iter().find_map(|a| match a {
            Ability::Static(StaticAbility::AsEntersExile {
                filter, max, min, ..
            }) => Some((filter.clone(), max.clone(), min.clone())),
            _ => None,
        });
        if let Some((filter, max, min)) = exile {
            // Rule 107.3m: "up to X", X of the spell it was.
            let max = max.map(|m| entering::counted_before(s, entering.object, &m, player));
            let candidates: Vec<ObjectId> = crate::engine::targets::matching_objects(
                s,
                &filter,
                Asker::new(player, Some(entering.object)),
            )
            .into_iter()
            .filter(|c| *c != entering.object && !entering.entered_with.contains(c))
            .collect();
            if !candidates.is_empty() && max != Some(0) {
                // Rule 609.3: "exile a card" with fewer there exiles them
                // all.
                let min = min.map_or(0, |m| {
                    entering::counted_before(s, entering.object, &m, player)
                        .min(candidates.len() as u32)
                });
                s.pending = Some(crate::state::Decision::EnterExiling {
                    player,
                    object: entering.object,
                    candidates,
                    max,
                    min,
                    wanted: wanted_for(s, entering.object, player, &filter),
                });
                return true;
            }
        }
        s.entering[0].exile_decided = true;
    }
    // Rules 614.12 / 701.4a: "you may behold a [quality]; if you don't, it
    // enters tapped". With nothing to behold, it enters tapped.
    let beholds = entry_abilities(s, entering.object).iter().any(|a| {
        matches!(
            a,
            Ability::Static(StaticAbility::BeholdOrEntersTapped { .. })
        )
    });
    if beholds && entering.beheld.is_none() {
        if crate::mechanics::behold::candidates_as_enters(s, entering.object).is_empty() {
            s.object_mut(entering.object).unwrap().tapped = true;
            let card = s.name_arg(entering.object);
            s.log(
                if crate::mechanics::behold::reveals_as_enters(s, entering.object) {
                    msg!("log-nothing-to-reveal-tapped", card = card)
                } else {
                    msg!("log-nothing-to-behold-tapped", card = card)
                },
            );
            s.entering[0].beheld = Some(false);
        } else {
            s.pending = Some(crate::state::Decision::EnterChoice {
                player,
                object: entering.object,
                kind: EnterChoiceKind::BeholdOrEnterTapped,
                looked: vec![],
                options: vec![],
            });
            return true;
        }
    }
    // Rules 614.1c / 614.12a: "you may have this enter tapped".
    if !entering.tapped_decided && may_enter_tapped(s, entering.object).is_some() {
        s.pending = Some(crate::state::Decision::EnterChoice {
            player,
            object: entering.object,
            kind: EnterChoiceKind::MayEnterTapped,
            looked: vec![],
            options: vec![],
        });
        return true;
    }
    // Rules 702.82a / 702.82c: devour: sacrifice any number as it enters.
    if entering.devoured.is_none() {
        if let Some(candidates) =
            crate::mechanics::devour::candidates(s, entering.object, &entering.entered_with)
            && !candidates.is_empty()
        {
            s.pending = Some(crate::state::Decision::EnterSacrificing {
                player,
                object: entering.object,
                candidates,
                wanted: crate::mechanics::devour::wanted(s, entering.object),
            });
            return true;
        }
        s.entering[0].devoured = Some(0);
    }
    // Rules 702.38a-b: each amplify instance asks.
    if entering.amplified.len() < crate::mechanics::amplify::instances(s, entering.object).len() {
        let candidates = crate::mechanics::amplify::candidates(s, entering.object);
        if candidates.is_empty() {
            s.entering[0].amplified.push(0);
            return ask_enter_choice(s);
        }
        s.pending = Some(crate::state::Decision::EnterRevealing {
            player,
            object: entering.object,
            candidates,
        });
        return true;
    }
    // Rules 702.136a-b: each riot instance asks.
    if (entering.riots.len() as u32) < crate::mechanics::riot::instances(s, entering.object) {
        s.pending = Some(crate::state::Decision::EnterChoice {
            player,
            object: entering.object,
            kind: EnterChoiceKind::Riot,
            looked: vec![],
            options: vec![],
        });
        return true;
    }
    // Rule 702.104a: each tribute instance asks the chosen opponent (in a
    // two-player game, the only one); with none, tribute isn't paid.
    if let Some(n) = crate::mechanics::tribute::instances(s, entering.object)
        .get(entering.tributes.len())
        .copied()
    {
        let controller = s.object(entering.object).map_or(player, |o| o.controller);
        match s.opponents(controller).first().copied() {
            Some(opponent) => {
                s.pending = Some(crate::state::Decision::EnterChoice {
                    player: opponent,
                    object: entering.object,
                    kind: EnterChoiceKind::Tribute(n),
                    looked: vec![],
                    options: vec![],
                });
                return true;
            }
            None => {
                crate::mechanics::tribute::answer(s, entering.object, None, n, false);
                return ask_enter_choice(s);
            }
        }
    }
    // Rule 702.98a: each unleash instance asks.
    if (entering.unleashes.len() as u32) < crate::mechanics::unleash::instances(s, entering.object)
    {
        s.pending = Some(crate::state::Decision::EnterChoice {
            player,
            object: entering.object,
            kind: EnterChoiceKind::Unleash,
            looked: vec![],
            options: vec![],
        });
        return true;
    }
    // Rules 614.1c / 614.12: "enters with your choice of [counters]".
    if !counter_choices_left(s, entering.object, &entering.chosen_counters).is_empty() {
        s.pending = Some(crate::state::Decision::EnterChoice {
            player,
            object: entering.object,
            kind: EnterChoiceKind::Counter,
            looked: vec![],
            options: vec![],
        });
        return true;
    }
    // Rules 310.9a / 310.12a: as a battle enters, its controller chooses its
    // protector among several candidates (one is chosen at once, in
    // `complete_entry_with`).
    let candidates = protector_choice(s, entering.object);
    if candidates.len() > 1 {
        s.pending = Some(crate::state::Decision::ChoosePlayer {
            player,
            candidates,
            object: entering.object,
            chosen_player: false,
            protector: true,
        });
        return true;
    }
    // Rules 702.155b / 715.3b: a Saga with read ahead: "as this Saga
    // enters, choose a number between one and this Saga's final chapter
    // number" (with only one, it's chosen).
    if let Some(max) = crate::mechanics::read_ahead::chapter_choice(s, entering.object) {
        if max <= 1 {
            s.object_mut(entering.object).unwrap().chosen_number = Some(1);
        } else {
            s.pending = Some(crate::state::Decision::EnterChoice {
                player,
                object: entering.object,
                kind: EnterChoiceKind::Number {
                    min: 1,
                    max: Some(max),
                },
                looked: vec![],
                options: vec![],
            });
            return true;
        }
    }
    // Rule 508.4: entering attacking with more than one thing to attack.
    if entering.attack_target.is_none() && attack_choice(s, entering.object).is_some() {
        s.pending = Some(crate::state::Decision::EnterChoice {
            player,
            object: entering.object,
            kind: EnterChoiceKind::AttackTarget,
            looked: vec![],
            options: vec![],
        });
        return true;
    }
    let Some(obj) = s.object(entering.object) else {
        return false;
    };
    let own = entry_abilities(s, obj.id);
    let choose = own.iter().find_map(|a| match a {
        Ability::Static(StaticAbility::AsEntersChoose {
            kind,
            look_at_opponents_hand,
            among,
            among_opponents_hands,
            by_opponent,
            ..
        }) => (enter_choice_unmade(s, obj, *kind, entering.life_paid)
            && !entering.no_choice.contains(kind))
        .then_some((
            *kind,
            *look_at_opponents_hand,
            if *among_opponents_hands {
                vec![]
            } else {
                enter_choice_options(obj, *kind, among)
            },
            *among_opponents_hands,
            *by_opponent,
        )),
        // Rule 205.2a.
        Ability::Static(StaticAbility::AsEntersChooseSharedCardType { of })
            if enter_choice_unmade(s, obj, EnterChoiceKind::CardType, None)
                && !entering.no_choice.contains(&EnterChoiceKind::CardType) =>
        {
            Some((
                EnterChoiceKind::CardType,
                false,
                shared_card_types(s, obj.id, of),
                false,
                false,
            ))
        }
        Ability::Static(StaticAbility::AlsoAsTurnedFaceUp(inner))
            if !entering.becomes_chosen
                && matches!(&**inner, StaticAbility::AsEntersBecomes { .. }) =>
        {
            let StaticAbility::AsEntersBecomes { options, .. } = &**inner else {
                unreachable!()
            };
            Some((
                EnterChoiceKind::Becomes {
                    options: options.len() as u32,
                },
                false,
                vec![],
                false,
                false,
            ))
        }
        // Rules 607.2g / 614.12: the most, as things are before it enters.
        Ability::Static(StaticAbility::AsEntersPayLife { max })
            if obj.life_paid_on_entry.is_none() =>
        {
            let max = entering::counted_before(s, obj.id, max, obj.controller);
            Some((
                EnterChoiceKind::PayLifeUpTo { max },
                false,
                vec![],
                false,
                false,
            ))
        }
        Ability::Static(StaticAbility::AsEntersBecomes { options, .. })
            if !entering.becomes_chosen =>
        {
            Some((
                EnterChoiceKind::Becomes {
                    options: options.len() as u32,
                },
                false,
                vec![],
                false,
                false,
            ))
        }
        _ => None,
    });
    let Some((kind, look, mut options, among_revealed, by_opponent)) = choose else {
        // Every choice is made: finish entering, then go on to the next
        // permanent that entered at the same time (rule 614.12b: its
        // choices are made knowing what the earlier ones cost).
        // Rule 702.82a: a permanent entering with it whose devour choice
        // isn't made yet makes its choices first, so that everything the
        // batch devours is sacrificed at once (rulings).
        if !entering.devouring.is_empty()
            && let Some(i) = crate::mechanics::devour::undecided_batch_mate(s, &entering)
        {
            let mate = s.entering.remove(i);
            s.entering.insert(0, mate);
            return ask_enter_choice(s);
        }
        crate::mechanics::devour::sacrifice_held(s, &entering);
        crate::mechanics::devour::set_power_toughness(s, entering.object);
        let entering = s.entering[0].clone();
        let counters = crate::mechanics::devour::counters(s, entering.object, &entering)
            .into_iter()
            .chain(crate::mechanics::amplify::counters(
                s,
                entering.object,
                &entering,
            ))
            .chain(crate::mechanics::riot::counters(&entering))
            .chain(crate::mechanics::unleash::counters(&entering))
            .chain(entering.chosen_counters.iter().map(|k| (k.clone(), 1)))
            .chain(entering.copy_enters_with.iter().cloned())
            .map(|(kind, n)| (kind, n, None))
            .chain(crate::mechanics::tribute::counters(s, &entering))
            .collect();
        s.entering.remove(0);
        if entering.copy_enters_tapped
            && let Some(o) = s.object_mut(entering.object)
        {
            o.put_onto_battlefield_tapped = true;
        }
        complete_entry_with(
            s,
            entering.object,
            counters,
            entering.attack_target,
            &entering.entered_with,
        );
        return s.pending.is_none() && ask_enter_choice(s);
    };
    // Rules 614.12a / 607.2d: "secretly choose an opponent": with two
    // players there's one to choose, so nobody is asked.
    if kind == EnterChoiceKind::SecretOpponent {
        let chosen = s.opponents(player).first().copied();
        if let Some(o) = s.object_mut(entering.object) {
            o.chosen_player = chosen;
            o.player_chosen_secretly_by = Some(player);
        }
        s.log(msg!(
            "log-secretly-chooses-player",
            player = s.player_arg(player)
        ));
        return chosen.is_some() && ask_enter_choice(s);
    }
    // Rules 614.12a / 607.2d: "choose a player / an opponent" (with only
    // one to choose, it's chosen).
    if matches!(kind, EnterChoiceKind::Player | EnterChoiceKind::Opponent) {
        let candidates = if kind == EnterChoiceKind::Opponent {
            s.opponents(player)
        } else {
            s.apnap_order()
        };
        match candidates.as_slice() {
            [] => {}
            [only] => {
                record_chosen_player(s, entering.object, *only);
                return ask_enter_choice(s);
            }
            _ => {
                s.pending = Some(crate::state::Decision::ChoosePlayer {
                    player,
                    candidates,
                    object: entering.object,
                    chosen_player: true,
                    protector: false,
                });
                return true;
            }
        }
    }
    // Rule 614.12a: "choose a card type shared among two [of these]".
    if own.iter().any(|a| {
        matches!(
            a,
            Ability::Static(StaticAbility::AsEntersChooseSharedCardType { .. })
        )
    }) && kind == EnterChoiceKind::CardType
        && options.len() <= 1
    {
        let only = options.pop();
        if only.is_none() || record_enter_choice(s, entering.object, kind, only, None).is_err() {
            s.entering[0].no_choice.push(kind);
        }
        return ask_enter_choice(s);
    }
    let mut looked = vec![];
    // Rules 701.20a / 614.12a: "each opponent reveals their hand; you
    // choose the name of a [kind] card revealed this way".
    if among_revealed {
        looked = s
            .opponents(player)
            .into_iter()
            .flat_map(|p| s.player(p).hand.clone())
            .collect();
        crate::visibility::show(s, &looked, None, crate::visibility::RevealEnds::Effect);
        options = names_among(s, &looked, kind);
        if options.is_empty() {
            s.log(msg!(
                "log-no-name-can-be-chosen",
                card = s.name_arg(entering.object)
            ));
            s.entering[0].no_choice.push(kind);
            return ask_enter_choice(s);
        }
    }
    if look {
        let opponents = s.opponents(player);
        let at = match (entering.looked_at, opponents.as_slice()) {
            (Some(p), _) => Some(p),
            (None, [only]) => Some(*only),
            (None, []) => None,
            (None, _) => {
                s.pending = Some(crate::state::Decision::ChoosePlayer {
                    player,
                    candidates: opponents,
                    object: entering.object,
                    chosen_player: false,
                    protector: false,
                });
                return true;
            }
        };
        if let Some(p) = at {
            looked = s.player(p).hand.clone();
            // Rule 701.20e: the entering permanent's controller looks at it.
            crate::visibility::show(
                s,
                &looked,
                Some(player),
                crate::visibility::RevealEnds::Effect,
            );
        }
    }
    // Rules 705.1-705.2: "flip a coin; heads it enters as A, tails as B":
    // the coin decides, not the player.
    if let EnterChoiceKind::Becomes { .. } = kind
        && by_coin_flip(s, entering.object)
    {
        let fixed = crate::engine::resolve::coins_come_up_heads(s, player);
        let times = if fixed {
            1
        } else {
            crate::engine::resolve::times_flipped(s, player)
        };
        let heads = (0..times).filter(|_| fixed || s.rng.number(2) == 0).count();
        s.log(msg!("log-coins-flipped", count = times, heads = heads));
        crate::engine::triggers::fire(
            s,
            crate::event::GameEvent::CoinsFlipped {
                player,
                count: 1,
                won: None,
            },
        );
        // Rule 614.1a: of coins that differ, the player chooses which one
        // counts, so what this becomes.
        let settled = heads == 0 || heads == times;
        let option = usize::from(heads == 0);
        if settled && record_enter_choice(s, entering.object, kind, None, Some(option)).is_ok() {
            return ask_enter_choice(s);
        }
    }
    // Rule 614.12a: "an opponent chooses", "each player chooses".
    let player = if kind == EnterChoiceKind::WordOfEachPlayer {
        s.object(entering.object)
            .and_then(|o| next_to_choose_a_word(s, o))
            .unwrap_or(player)
    } else if by_opponent {
        s.opponents(player).first().copied().unwrap_or(player)
    } else {
        player
    };
    s.pending = Some(crate::state::Decision::EnterChoice {
        player,
        object: entering.object,
        kind,
        looked,
        options,
    });
    true
}

/// Whether the object's "it becomes your choice of ..." is decided by a coin
/// flip (`StaticAbility::AsEntersBecomes::by_coin_flip`).
fn by_coin_flip(s: &GameState, object: ObjectId) -> bool {
    s.object(object).is_some_and(|o| {
        o.card.abilities.iter().any(|a| {
            matches!(a, Ability::Static(st)
                if matches!(st.as_enters(), StaticAbility::AsEntersBecomes { by_coin_flip: true, .. }))
        })
    })
}

/// Rule 708.11: the "as this enters or is turned face up" choices
/// (`StaticAbility::AlsoAsTurnedFaceUp`) of the permanent `by` is turning
/// face up (the first `s.entering` record), made while it's being turned:
/// the copy choice first (707.6), then "it becomes your choice of ...".
/// Once made, its turning face up finishes.
fn ask_face_up_choice(s: &mut GameState, entering: &EnteringChoice, by: PlayerId) -> bool {
    let id = entering.object;
    let Some(obj) = s.object(id).filter(|o| o.is_on_battlefield()) else {
        s.entering.remove(0);
        return false;
    };
    let player = obj.controller;
    if !entering.copy_decided {
        if let Some((of, _, _)) = copy_choice(s, obj, true) {
            let candidates: Vec<ObjectId> =
                crate::engine::targets::matching_objects(s, &of, Asker::new(player, Some(id)))
                    .into_iter()
                    .filter(|c| *c != id)
                    .collect();
            if !candidates.is_empty() {
                s.pending = Some(crate::state::Decision::EnterAsCopy {
                    player,
                    object: id,
                    candidates,
                    wanted: wanted_for(s, id, player, &of),
                });
                return true;
            }
        }
        s.entering[0].copy_decided = true;
    }
    if !entering.becomes_chosen
        && let Some(obj) = s.object(id)
    {
        let options = obj.card.abilities.iter().find_map(|a| match a {
            Ability::Static(StaticAbility::AlsoAsTurnedFaceUp(inner)) => match &**inner {
                StaticAbility::AsEntersBecomes { options, .. } => Some(options.len() as u32),
                _ => None,
            },
            _ => None,
        });
        if let Some(options) = options {
            s.pending = Some(crate::state::Decision::EnterChoice {
                player,
                object: id,
                kind: EnterChoiceKind::Becomes { options },
                looked: vec![],
                options: vec![],
            });
            return true;
        }
    }
    s.entering.remove(0);
    crate::mechanics::face_down::finish_turning_face_up(s, by, id);
    s.pending.is_none() && ask_enter_choice(s)
}

/// Rule 708.11: whether the permanent `id`, being turned face up, has an
/// "as this enters or is turned face up" choice to make.
pub(crate) fn has_face_up_choice(s: &GameState, id: ObjectId) -> bool {
    s.object(id).is_some_and(|o| {
        o.card
            .abilities
            .iter()
            .any(|a| matches!(a, Ability::Static(StaticAbility::AlsoAsTurnedFaceUp(_))))
    })
}

/// Rule 708.11: the permanent `id` is being turned face up by `by` and
/// waits for its "as this is turned face up" choices, made before
/// anything else happens (`ask_enter_choice`).
pub(crate) fn await_face_up_choice(s: &mut GameState, id: ObjectId, by: PlayerId) {
    s.entering.insert(
        0,
        EnteringChoice {
            object: id,
            looked_at: None,
            life_paid: None,
            copy_decided: false,
            choose_enchanted: false,
            exile_decided: false,
            object_chosen: false,
            beheld: None,
            tapped_decided: false,
            devoured: None,
            devouring: vec![],
            amplified: vec![],
            may_enter: false,
            held_event: None,
            zone_was: vec![],
            riots: vec![],
            tributes: vec![],
            unleashes: vec![],
            chosen_counters: vec![],
            no_choice: vec![],
            entered_with: vec![],
            attack_target: None,
            turning_face_up: Some(by),
            becomes_chosen: false,
            copy_enters_tapped: false,
            copy_enters_with: vec![],
        },
    );
}

/// Rule 201.4a: the distinct names of `cards` a choice of `kind` allows,
/// in order.
fn names_among(s: &GameState, cards: &[ObjectId], kind: EnterChoiceKind) -> Vec<String> {
    let mut names: Vec<String> = vec![];
    for id in cards {
        let name = s.name_of(*id);
        if let Ok(n) = chosen_card_name(s, &kind, &name)
            && !names.contains(&n)
        {
            names.push(n);
        }
    }
    names
}

/// Rule 205.2a: the card types at least two of the objects matching `of`
/// have, for the entering permanent `object`.
fn shared_card_types(s: &GameState, object: ObjectId, of: &ObjectFilter) -> Vec<String> {
    let by = s
        .object(object)
        .map_or(crate::ids::PlayerId(0), |o| o.controller);
    let types: Vec<_> =
        crate::engine::targets::matching_objects(s, of, Asker::new(by, Some(object)))
            .into_iter()
            .filter_map(|id| s.characteristics_arc(id))
            .collect();
    CardType::ALL
        .iter()
        .filter(|t| types.iter().filter(|c| c.has_type(**t)).count() >= 2)
        .map(|t| format!("{t:?}"))
        .collect()
}

/// Rule 614.12a: the answers an "as this enters, choose ..." allows, by
/// name, for `object`: those its ability lists, or every card type (205.2a) / basic land
/// type (305.6); empty for a choice of any name of its kind.
fn enter_choice_options(
    object: &crate::object::GameObject,
    kind: EnterChoiceKind,
    among: &[String],
) -> Vec<String> {
    if !among.is_empty() {
        return among.to_vec();
    }
    match kind {
        EnterChoiceKind::CardType => crate::card::CardType::ALL
            .iter()
            .map(|t| format!("{t:?}"))
            .collect(),
        EnterChoiceKind::BasicLandType => ["Plains", "Island", "Swamp", "Mountain", "Forest"]
            .iter()
            .map(|t| t.to_string())
            .collect(),
        // Rule 205.3i.
        EnterChoiceKind::LandType => crate::subtypes::LAND_TYPES
            .iter()
            .map(|t| t.to_string())
            .collect(),
        // "Two basic land types" are two different ones.
        EnterChoiceKind::SecondBasicLandType => crate::subtypes::BASIC_LAND_TYPES
            .iter()
            .filter(|(t, _)| object.chosen_creature_type.as_deref() != Some(*t))
            .map(|(t, _)| t.to_string())
            .collect(),
        // Rule 205.3j.
        EnterChoiceKind::PlaneswalkerType => crate::subtypes::PLANESWALKER_TYPES
            .iter()
            .map(|t| t.to_string())
            .collect(),
        _ => vec![],
    }
}

/// Rules 400.4a / 303.4g: whether the card `id` could be put onto the
/// battlefield from where it is under `player`'s control by an effect that
/// doesn't say what it would be attached to: a permanent card (not an
/// instant or sorcery), and an Aura only with something it could enchant
/// (as `move_object` decides).
pub(crate) fn could_enter_battlefield(s: &GameState, id: ObjectId, player: PlayerId) -> bool {
    let Some(chars) = s.characteristics_arc(id) else {
        return false;
    };
    if chars.has_type(CardType::Instant) || chars.has_type(CardType::Sorcery) {
        return false;
    }
    !has_enchant(s, id) || could_enchant(s, id, player, &[])
}

/// Whether `id` has something to be attached to as it enters: an Aura,
/// enchanting objects or players (rules 303.4a / 702.5d).
pub(super) fn has_enchant(s: &GameState, id: ObjectId) -> bool {
    crate::engine::targets::enchant_filter_of(s, id).is_some()
        || s.object(id)
            .is_some_and(|o| o.card.enchant_player().is_some())
}

/// Rule 303.4g: whether there's an object or player the Aura `aura`,
/// entering under `player`'s control, could enchant.
pub(super) fn could_enchant(
    s: &GameState,
    aura: ObjectId,
    player: PlayerId,
    entered_with: &[ObjectId],
) -> bool {
    !enchant_candidates(s, aura, player, entered_with).is_empty()
        || !player_candidates(s, aura, player).is_empty()
}

/// Rules 303.4f / 702.5d: the players the Aura `aura`, controlled by
/// `controller`, can enchant (702.16c: not one with protection from it).
pub(crate) fn player_candidates(
    s: &GameState,
    aura: ObjectId,
    controller: PlayerId,
) -> Vec<PlayerId> {
    let Some(filter) = s.object(aura).and_then(|o| o.card.enchant_player()) else {
        return vec![];
    };
    s.players
        .iter()
        .map(|p| p.id)
        .filter(|p| enchants_player_ok(s, filter, controller, *p))
        .filter(|p| !crate::engine::targets::player_protected_from(s, *p, aura))
        .collect()
}

/// Rule 303.4f: what an Aura (`aura`, entering under `player`'s control)
/// could legally enchant, chosen as it enters: permanents its enchant
/// ability allows, other than itself, a permanent entering at the same time
/// (in the open batch of simultaneous entries, or `entered_with` it) and one
/// with protection from it (702.16c). It doesn't target them, so hexproof
/// and the like don't matter.
fn enchant_candidates(
    s: &GameState,
    aura: ObjectId,
    player: PlayerId,
    entered_with: &[ObjectId],
) -> Vec<ObjectId> {
    // Rule 303.4f: "attached to a [filter] of your choice": among those.
    let among = s
        .object(aura)
        .and_then(|o| o.put_onto_battlefield_enchanting.clone());
    let batch = s.simultaneous_entries.as_deref().unwrap_or_default();
    // Rule 303.4a: "enchant creature card in a graveyard".
    let graveyards = crate::engine::targets::enchant_filter_of(s, aura)
        .is_some_and(|f| f.zone == crate::target::FilterZone::Graveyard)
        .then(|| {
            s.objects
                .values()
                .filter(|o| matches!(o.zone, Zone::Graveyard(_)))
                .map(|o| o.id)
        })
        .into_iter()
        .flatten();
    s.battlefield
        .iter()
        .copied()
        .chain(graveyards)
        .filter(|t| !entered_with.contains(t) && !batch.contains(t))
        .filter(|t| crate::engine::targets::can_enchant(s, aura, *t, player))
        // Rule 702.16c.
        .filter(|t| !crate::engine::targets::protected_from(s, *t, Some(aura)))
        .filter(|t| {
            among.as_ref().is_none_or(|f| {
                crate::engine::targets::object_matches(s, f, *t, Asker::new(player, Some(aura)))
            })
        })
        .collect()
}

pub(super) fn attach_entering_aura(s: &mut GameState, aura: ObjectId, to: ObjectId) {
    if let Some(o) = s.object_mut(aura) {
        o.put_onto_battlefield_enchanting = None;
    }
    s.log(msg!(
        "log-enters-attached",
        card = s.name_arg(aura),
        to = s.name_arg(to)
    ));
    attach(s, aura, to);
}

/// Answers a `Decision::ChooseEnchanted` (rule 303.4f): the Aura becomes
/// attached to the chosen object, then its entry goes on.
pub(crate) fn answer_choose_enchanted(
    s: &mut GameState,
    object: ObjectId,
    candidates: &[ObjectId],
    chosen: &[ObjectId],
) -> Result<(), InvalidAction> {
    let [to] = chosen else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-aura-choose-one"),
        });
    };
    if !candidates.contains(to) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-aura-cant-enchant", object = to.to_string()),
        });
    }
    attach_entering_aura(s, object, *to);
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
        e.choose_enchanted = false;
    }
    s.pending = None;
    Ok(())
}

/// Answers a `Decision::EnterChoice` (rule 614.12a): records the choice,
/// then play continues (the entry completes when priority is next given).
pub(crate) fn answer_enter_choice(
    s: &mut GameState,
    object: ObjectId,
    kind: EnterChoiceKind,
    name: Option<String>,
    option: Option<usize>,
) -> Result<(), InvalidAction> {
    record_enter_choice(s, object, kind, name, option)?;
    s.pending = None;
    Ok(())
}

/// Answers a `Decision::EnterAsCopy` (rules 614.1c, 707.5): with a chosen
/// object, the entering permanent's copiable values become that object's
/// (707.2, 613.2a) with the exceptions applied (707.9b); what it really is is
/// kept in `original_card`. It keeps everything that isn't a copiable value,
/// such as having been cast (601.2i). "When you do" then triggers (603.12)
/// whose `Objects::Triggering` is the copied object.
pub(crate) fn answer_enter_as_copy(
    s: &mut GameState,
    object: ObjectId,
    candidates: &[ObjectId],
    chosen: &[ObjectId],
) -> Result<(), InvalidAction> {
    let chosen = match chosen {
        [] => None,
        [c] if candidates.contains(c) => Some(*c),
        _ => {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-copy-choose-one"),
            });
        }
    };
    let Some(obj) = s.object(object) else {
        return Err(InvalidAction::NoSuchObject(object));
    };
    let copy = entering_copy(s, obj).map(|(_, except, then)| (except, then));
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
        e.copy_decided = true;
    }
    s.pending = None;
    if let (Some(chosen), Some((except, then))) = (chosen, copy) {
        // Rule 707.9g: a later copy effect means the "when you do" ability
        // linked to an earlier one doesn't trigger.
        s.pending_triggers
            .retain(|t| !(t.source == object && t.ability_index.is_none() && t.text.is_none()));
        // Rule 707.8: the face that's up, not the double-faced card.
        let original = s.object(chosen).map(|o| o.copiable_values().face_copy());
        if let Some(mut card) = original {
            let obj = s.object(object).unwrap();
            let own = obj
                .original_card
                .clone()
                .unwrap_or_else(|| obj.card.clone());
            // Rules 707.9b / 719.3b: exceptions about its own values read
            // them as it enters (prototyped, if it was cast so).
            let own_values = crate::mechanics::prototype::own_values(obj);
            let ctx = entering_context(s, object);
            let except = except.computed(|a| crate::engine::resolve::amount(s, &ctx, a));
            let types = |card: &CardDefinition| permanent_types_as(s, object, card);
            let mut extra = copy_with_exceptions(&mut card, &own_values, &except, &types);
            // Rule 702.128b: "if this creature was embalmed".
            let embalmed = obj.embalmed;
            extra.extend(conditional_exceptions(
                s,
                &mut card,
                &own_values,
                &except,
                (chosen, object, obj.controller),
                embalmed,
                &types,
            ));
            extra.extend(copied_object_counters(
                s,
                &except,
                chosen,
                object,
                obj.controller,
            ));
            // Rules 707.9e / 614.1c / 107.3m: "except it enters with X
            // additional +1/+1 counters": N computed now, X the value chosen
            // for the spell it was.
            extra.extend(
                except
                    .enters_with
                    .iter()
                    .map(|(k, a)| {
                        (
                            k.clone(),
                            crate::engine::resolve::amount(s, &ctx, a).max(0) as u32,
                        )
                    })
                    .filter(|(_, n)| *n > 0),
            );
            s.log(msg!(
                "log-enters-as-copy",
                card = Arg::name(own.name.clone()),
                copied = s.name_arg(chosen)
            ));
            // Rule 707.9g: copying a card that itself may enter as a copy
            // gives it that replacement too, applied after this one.
            let copies_again = card.abilities.iter().any(|a| {
                matches!(a, Ability::Static(st)
                        if matches!(st.as_enters(), StaticAbility::EntersAsCopy { .. }))
            });
            if copies_again && let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
                e.copy_decided = false;
            }
            // Rules 611.2b / 708.8: "until this creature is turned face
            // down": what it was comes back as it's turned face down. Rule
            // 613.7: over a copy that will end (it became a copy of this as
            // it entered), it's recorded with no duration, so that it still
            // decides then.
            let over_another = s.continuous_effects.iter().any(|e| {
                e.affected.first() == Some(&object)
                    && matches!(e.kind, crate::state::ContinuousEffectKind::CopyEnds { .. })
            });
            if except.until_turned_face_down || over_another {
                let me = s.object(object).unwrap();
                // Any choice it makes as it enters is for what it copied.
                let kind = crate::mechanics::merge::copy_ends(me, Default::default());
                crate::engine::resolve::add_continuous_with(
                    s,
                    kind,
                    vec![object],
                    if except.until_turned_face_down {
                        Duration::UntilTurnedFaceDown(object)
                    } else {
                        Duration::Permanent
                    },
                );
            }
            let obj = s.object_mut(object).unwrap();
            obj.card = card.into();
            obj.original_card = Some(own);
            obj.set_half();
            crate::mechanics::merge::became_a_copy(obj);
            // Rules 303.4f / 707.6: a copy of an Aura needs something to
            // enchant, chosen once what it copies is settled.
            let unattached = obj.attached_to.is_none() && obj.attached_to_player.is_none();
            let chooses = unattached && has_enchant(s, object);
            // Rules 614.1c / 707.9e: "enters tapped as a copy", "enters with
            // an additional counter": kept until its entry completes, in
            // place of what an earlier copy effect gave it.
            let mut put_now = vec![];
            if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
                e.choose_enchanted = chooses;
                if e.turning_face_up.is_some() {
                    put_now = extra;
                } else {
                    e.copy_enters_tapped = except.enters_tapped;
                    e.copy_enters_with = extra;
                }
            }
            for ability in &except.until_end_of_turn {
                crate::engine::resolve::add_continuous_with(
                    s,
                    crate::state::ContinuousEffectKind::GainAbility(Box::new(ability.clone())),
                    vec![object],
                    crate::state::Duration::UntilEndOfTurn,
                );
            }
            let by = s.object(object).unwrap().controller;
            for (counter, n) in put_now {
                crate::engine::resolve::put_counters(s, object, &counter, n, by);
            }
            let obj = s.object_mut(object).unwrap();
            if let Some(effect) = then {
                let controller = obj.controller;
                let source_name = obj.card.name.clone();
                // Its own card says so, not the one it's now a copy of.
                let own_card = obj.original_card.clone();
                let mut origin = s.origin_of(object, None);
                if let Some(own) = own_card {
                    origin.name = own.name.clone();
                    origin.oracle_id = own.oracle_id.clone();
                }
                s.log(msg!(
                    "log-reflexive-triggers",
                    source = Arg::name(source_name.clone())
                ));
                s.pending_triggers.push(crate::state::PendingTrigger {
                    doubled_by: vec![],
                    source_found: None,
                    granted_by: None,
                    target_chooser: None,
                    source_transformations: None,
                    controller,
                    source: object,
                    source_name,
                    targets: vec![],
                    effect,
                    triggering: Some(crate::target::Target::Object(chosen)),
                    triggering_player: None,
                    triggering_related: None,
                    triggering_targets: None,
                    event_amount: 0,
                    event_excess: 0,
                    event_mana: vec![],
                    votes: vec![],
                    event_counters: vec![],
                    preset_targets: vec![],
                    outer_roles: Default::default(),
                    ability_index: None,
                    ability_identity: None,
                    text: None,
                    created_by: Some(Box::new(crate::state::CreatedBy {
                        origin,
                        when: crate::state::TriggersWhen::Reflexive,
                    })),
                    modes: vec![],
                    modes_once: false,
                    modes_choose: 0,
                    modes_chosen: vec![],
                    batch: None,
                    x: 0,
                    group: None,
                    group_objects: vec![],
                    ability_id: None,
                    modes_up_to: false,
                    modes_min: 0,
                    modes_once_each_turn: false,
                    modes_at_random: false,
                    modes_choose_amount: None,
                    backup: false,
                });
            }
        }
    }
    Ok(())
}

/// What each "as this enters, choose a [object]" of the entering permanent
/// does with it, if anything (rules 614.12a, 614.1c).
fn chooses_object(s: &GameState, id: ObjectId) -> Vec<Option<crate::effect::Effect>> {
    entry_abilities(s, id)
        .iter()
        .filter_map(|a| match a {
            Ability::Static(StaticAbility::AsEntersChooseObject { then, .. }) => {
                Some(then.as_deref().cloned())
            }
            _ => None,
        })
        .collect()
}

/// Rules 614.1c / 614.12 / 707.5-6: `id` was made a copy; if it's still entering ("as
/// this enters, ... If you do, it enters as a copy of [that card]"), what
/// it copied says how it goes on entering: its own "as this enters"
/// choices are still to be made. What it exiled before that isn't linked to
/// the copied abilities (607.2a).
pub(crate) fn copied_as_it_enters(s: &mut GameState, id: ObjectId) {
    let Some(e) = s.entering.iter_mut().find(|e| e.object == id) else {
        return;
    };
    e.copy_decided = false;
    e.may_enter = false;
    e.object_chosen = false;
    if let Some(o) = s.object_mut(id) {
        o.exiled_with.clear();
    }
}

/// Answers a `Decision::EnterChooseObject` (rule 614.12a): notes the
/// chosen object's copiable values (707.2c: a copy effect based on them is
/// fixed as it begins).
#[allow(clippy::too_many_arguments)]
pub(crate) fn answer_enter_choose_object(
    s: &mut GameState,
    object: ObjectId,
    candidates: &[ObjectId],
    chosen: &[ObjectId],
    optional: bool,
    count: u32,
    any_number: bool,
) -> Result<(), InvalidAction> {
    // "You may": choosing nothing does nothing.
    if optional && chosen.is_empty() {
        if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
            e.object_chosen = true;
        }
        s.pending = None;
        return Ok(());
    }
    if count > 1 || any_number {
        return answer_enter_choose_objects(s, object, candidates, chosen, count, any_number);
    }
    let [c] = chosen else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-choose-one-candidate"),
        });
    };
    if !candidates.contains(c) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-cant-be-chosen", object = c.to_string()),
        });
    }
    note_chosen_object(s, object, *c);
    // Rule 614.1c: "as this enters, [do something to] a [filter]": the
    // action on the chosen object, as it enters.
    let own = chooses_object(s, object);
    // The choice is made: `then` may ask something itself, and may make it
    // a copy of a card with such a choice of its own (707.5).
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
        e.object_chosen = true;
    }
    s.pending = None;
    if let Some(then) = own.iter().flatten().next().cloned() {
        follow_enter_choice(s, object, &then, &[*c]);
    }
    // Rule 616.1f: one it has now that `then` changed its text is still to
    // be applied.
    if chooses_object(s, object) != own
        && let Some(e) = s.entering.iter_mut().find(|e| e.object == object)
    {
        e.object_chosen = false;
    }
    Ok(())
}

/// Rule 614.1c: `then`, what an "as this enters, choose a [object]" says to
/// do with the `chosen` (made a copy, it has choices of its own still to
/// make: `copied_as_it_enters`).
fn follow_enter_choice(
    s: &mut GameState,
    object: ObjectId,
    then: &crate::effect::Effect,
    chosen: &[ObjectId],
) {
    let mut ctx = entering_context(s, object);
    ctx.last_chosen = chosen.to_vec();
    ctx.call(Name::CHOSEN, Outcome::of(chosen.to_vec()));
    crate::engine::resolve::execute(s, then, &ctx);
}

/// Answers a `Decision::EnterChooseObject` naming `count` (more than one)
/// objects (rules 614.12a / 614.1c): exactly that many different
/// candidates; `then` follows with them all as `Objects::LastChosen`.
fn answer_enter_choose_objects(
    s: &mut GameState,
    object: ObjectId,
    candidates: &[ObjectId],
    chosen: &[ObjectId],
    count: u32,
    any_number: bool,
) -> Result<(), InvalidAction> {
    for (i, id) in chosen.iter().enumerate() {
        if !candidates.contains(id) || chosen[..i].contains(id) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-cant-be-chosen", object = id.to_string()),
            });
        }
    }
    // Rule 107.1c: "any number" is any of the candidates.
    if !any_number && chosen.len() != count as usize {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-choose-exactly", count = count),
        });
    }
    for c in chosen {
        s.log(msg!(
            "log-permanent-chooses",
            card = s.name_arg(object),
            chosen = s.name_arg(*c)
        ));
    }
    let own = chooses_object(s, object);
    // The choice is made: `then` may ask something itself, and may make it
    // a copy of a card with such a choice of its own (707.5).
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
        e.object_chosen = true;
    }
    s.pending = None;
    if let Some(then) = own.iter().flatten().next().cloned() {
        follow_enter_choice(s, object, &then, chosen);
    }
    // Rule 616.1f: one it has now that `then` changed its text is still to
    // be applied.
    if chooses_object(s, object) != own
        && let Some(e) = s.entering.iter_mut().find(|e| e.object == object)
    {
        e.object_chosen = false;
    }
    Ok(())
}

/// Answers a `Decision::EnterExiling` (rule 614.13): the chosen cards are
/// exiled with the entering permanent (607.2a); 614.13a: each at most
/// once (a card already leaving with it can't be chosen again).
pub(crate) fn answer_enter_exiling(
    s: &mut GameState,
    object: ObjectId,
    candidates: &[ObjectId],
    max: Option<u32>,
    min: u32,
    chosen: &[ObjectId],
) -> Result<(), InvalidAction> {
    for (i, id) in chosen.iter().enumerate() {
        if !candidates.contains(id) || chosen[..i].contains(id) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!("errors-exile-this-way", object = id.to_string()),
            });
        }
    }
    if let Some(max) = max
        && chosen.len() as u32 > max
    {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-exile-up-to", max = max),
        });
    }
    if (chosen.len() as u32) < min {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-exile-at-least", min = min),
        });
    }
    s.pending = None;
    let mut exiled = vec![];
    for id in chosen {
        s.log(msg!(
            "log-exiles-as-it-enters",
            card = s.name_arg(object),
            exiled = s.name_arg(*id)
        ));
        if let Some(new) = move_object(s, *id, Zone::Exile) {
            exiled.push(new);
            if let Some(o) = s.object_mut(object) {
                o.exiled_with.push(new);
            }
        }
    }
    // Rules 614.1c / 122.6a: what it does as it enters with the cards
    // exiled this way ("it enters with three +1/+1 counters on it for each
    // creature card exiled this way").
    let then = s.object(object).and_then(|o| {
        o.card.abilities.iter().find_map(|a| match a {
            Ability::Static(StaticAbility::AsEntersExile {
                then: Some(then), ..
            }) => Some((**then).clone()),
            _ => None,
        })
    });
    if let Some(then) = then {
        let mut ctx = entering_context(s, object);
        ctx.call(Name::EXILED, Outcome::of(exiled.clone()));
        ctx.last_moved = exiled;
        crate::engine::resolve::execute(s, &then, &ctx);
    }
    if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
        e.exile_decided = true;
    }
    Ok(())
}

/// Answers a `Decision::ChoosePlayer`: "the chosen player" of an entering
/// permanent (`chosen_player`), or which opponent's hand it looks at before
/// its "as this enters" choice.
pub(crate) fn answer_choose_player(
    s: &mut GameState,
    object: ObjectId,
    candidates: &[PlayerId],
    option: usize,
    chosen_player: bool,
    protector: bool,
) -> Result<(), InvalidAction> {
    let Some(chosen) = candidates.get(option).copied() else {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-choose-player-among",
                players = crate::queries::describe::or_list(
                    &candidates.iter().map(|p| p.to_string()).collect::<Vec<_>>()
                )
            ),
        });
    };
    if protector {
        record_protector(s, object, chosen);
    } else if chosen_player {
        record_chosen_player(s, object, chosen);
    } else if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
        e.looked_at = Some(chosen);
    }
    s.pending = None;
    Ok(())
}

/// Rules 310.9a / 310.12a: `player` is the entering battle's protector.
fn record_protector(s: &mut GameState, object: ObjectId, player: PlayerId) {
    if let Some(o) = s.object_mut(object) {
        o.protector = Some(player);
    }
    s.log(msg!(
        "log-protects",
        player = s.player_arg(player),
        card = s.name_arg(object)
    ));
}

/// Rules 310.9a / 310.12a: the players who may become the protector of
/// `id`, a battle entering the battlefield and without one yet (empty for
/// anything else).
fn protector_choice(s: &GameState, id: ObjectId) -> Vec<PlayerId> {
    let Some(obj) = s.object(id).filter(|o| o.protector.is_none()) else {
        return vec![];
    };
    match s.characteristics_arc(id) {
        Some(c) if crate::mechanics::battle::is_battle(&c) => {
            crate::mechanics::battle::protector_candidates(s, &c, obj.controller)
        }
        _ => vec![],
    }
}

/// Rules 614.12a / 607.2d: `player` is the entering permanent's "chosen
/// player".
fn record_chosen_player(s: &mut GameState, object: ObjectId, player: PlayerId) {
    if let Some(o) = s.object_mut(object) {
        o.chosen_player = Some(player);
    }
    s.log(msg!(
        "log-chooses-player-for",
        player = s.player_arg(s.object(object).map_or(player, |o| o.controller)),
        chosen = s.player_arg(player),
        card = s.name_arg(object)
    ));
}

/// Rule 614.12a: records an "as this enters" choice on the permanent.
pub(super) fn record_enter_choice(
    s: &mut GameState,
    object: ObjectId,
    kind: EnterChoiceKind,
    name: Option<String>,
    option: Option<usize>,
) -> Result<(), InvalidAction> {
    let bad = |reason: crate::i18n::Message| InvalidAction::InvalidChoice { reason };
    // Rule 614.12: "as this enters, you may pay N life; if you don't, it
    // enters tapped" (119.4: only with at least N life).
    if let EnterChoiceKind::PayLifeOrEnterTapped(n) = kind {
        let controller = s
            .object(object)
            .ok_or(InvalidAction::NoSuchObject(object))?
            .controller;
        let pay = match option {
            Some(1) => true,
            Some(0) => false,
            _ => return Err(bad(crate::i18n::msg!("errors-pay-life-or-tapped"))),
        };
        if pay && n > 0 && s.player(controller).life < n as i32 {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-need-life", life = n),
            });
        }
        if pay {
            crate::engine::damage::pay_life(s, controller, n as i32);
        } else {
            s.object_mut(object).unwrap().tapped = true;
            s.log(msg!("log-enters-tapped", card = s.name_arg(object)));
        }
        if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
            e.life_paid = Some(pay);
        }
        return Ok(());
    }
    // Rules 614.12 / 701.4a: "as this enters, you may behold a [quality].
    // If you don't, it enters tapped."
    if kind == EnterChoiceKind::BeholdOrEnterTapped {
        let behold = match option {
            Some(1) => true,
            Some(0) => false,
            _ => return Err(bad(crate::i18n::msg!("errors-behold-or-tapped"))),
        };
        if behold && crate::mechanics::behold::candidates_as_enters(s, object).is_empty() {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-nothing-to-behold"),
            });
        }
        if behold {
            // Rule 701.20a: or a card revealed from the hand.
            let player = s.player_arg(s.object(object).unwrap().controller);
            let card = s.name_arg(object);
            s.log(if crate::mechanics::behold::reveals_as_enters(s, object) {
                msg!("log-reveals-from-hand-for", player = player, card = card)
            } else {
                msg!("log-beholds-for", player = player, card = card)
            });
        } else {
            s.object_mut(object).unwrap().tapped = true;
            s.log(msg!("log-enters-tapped", card = s.name_arg(object)));
        }
        if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
            e.beheld = Some(behold);
        }
        return Ok(());
    }
    // Rule 614.1c: "you may have this enter tapped. If you do, [effect]".
    if kind == EnterChoiceKind::MayEnterTapped {
        let tapped = match option {
            Some(1) => true,
            Some(0) => false,
            _ => return Err(bad(crate::i18n::msg!("errors-may-enter-tapped"))),
        };
        let mut entered_with = vec![];
        if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
            e.tapped_decided = true;
            entered_with = e.entered_with.clone();
        }
        if tapped && let Some(then) = may_enter_tapped(s, object) {
            s.object_mut(object).unwrap().tapped = true;
            s.log(msg!("log-enters-tapped", card = s.name_arg(object)));
            let ctx = entering_context(s, object);
            before_it_enters(s, object, &entered_with, |s| {
                crate::engine::resolve::execute(s, &then, &ctx);
            });
        }
        return Ok(());
    }
    // Rules 614.1c / 614.12: one more kind of counter it enters with.
    if kind == EnterChoiceKind::Counter {
        let chosen = s
            .entering
            .iter()
            .find(|e| e.object == object)
            .map(|e| e.chosen_counters.clone())
            .unwrap_or_default();
        let left = counter_choices_left(s, object, &chosen);
        let Some(kind) = option.and_then(|i| left.get(i)).cloned() else {
            return Err(bad(crate::i18n::msg!("errors-counter-choice")));
        };
        s.log(msg!(
            "log-enters-with-chosen-counter",
            card = s.name_arg(object),
            counters = crate::engine::log::counters(1, &kind)
        ));
        if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
            e.chosen_counters.push(kind);
        }
        return Ok(());
    }
    // Rule 508.4: what it attacks as it enters.
    if kind == EnterChoiceKind::AttackTarget {
        let options = attack_choice(s, object).unwrap_or_default();
        let Some(target) = option.and_then(|i| options.get(i)).copied() else {
            return Err(bad(crate::i18n::msg!("errors-attack-target-answer")));
        };
        if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
            e.attack_target = Some(target);
        }
        return Ok(());
    }
    // Rule 702.104a: tribute, answered by the opponent asked.
    if let EnterChoiceKind::Tribute(n) = kind {
        let paid = match option {
            Some(1) => true,
            Some(0) => false,
            _ => return Err(bad(crate::i18n::msg!("errors-tribute-answer"))),
        };
        // The opponent the decision asked (the only one, two players).
        let opponent = s
            .object(object)
            .and_then(|o| s.opponents(o.controller).first().copied());
        crate::mechanics::tribute::answer(s, object, opponent, n, paid);
        return Ok(());
    }
    // Rule 702.136a: riot.
    if kind == EnterChoiceKind::Riot {
        let counter = match option {
            Some(1) => true,
            Some(0) => false,
            _ => return Err(bad(crate::i18n::msg!("errors-riot-answer"))),
        };
        crate::mechanics::riot::answer(s, object, counter);
        return Ok(());
    }
    // Rule 702.98a: unleash.
    if kind == EnterChoiceKind::Unleash {
        let counter = match option {
            Some(1) => true,
            Some(0) => false,
            _ => return Err(bad(crate::i18n::msg!("errors-unleash-answer"))),
        };
        crate::mechanics::unleash::answer(s, object, counter);
        return Ok(());
    }
    // Rules 614.12a / 607.2d: "choose a number between N and M".
    if let EnterChoiceKind::Number { min, max } = kind {
        let chosen = option
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| *n >= min && max.is_none_or(|max| *n <= max));
        let Some(n) = chosen else {
            return Err(bad(match max {
                Some(max) => {
                    crate::i18n::msg!("errors-choose-number-range", min = min, max = max)
                }
                None => crate::i18n::msg!("errors-number-at-least", min = min),
            }));
        };
        s.object_mut(object)
            .ok_or(InvalidAction::NoSuchObject(object))?
            .chosen_number = Some(n);
        s.log(msg!(
            "log-chooses-number-for",
            player = s.player_arg(s.object(object).unwrap().controller),
            number = n,
            card = s.name_arg(object)
        ));
        return Ok(());
    }
    // Rules 614.12a / 101.4: "each player chooses [word A] or [word B]".
    if kind == EnterChoiceKind::WordOfEachPlayer {
        let word = option
            .filter(|w| *w <= 1)
            .ok_or_else(|| bad(crate::i18n::msg!("errors-choose-0-or-1")))?;
        let obj = s
            .object(object)
            .ok_or(InvalidAction::NoSuchObject(object))?;
        let Some(player) = next_to_choose_a_word(s, obj) else {
            return Err(InvalidAction::NoDecisionPending);
        };
        if let Some((a, b)) = crate::queries::decision_words::anchor_words(&obj.card) {
            s.log(msg!(
                "log-chooses-word-for",
                player = s.player_arg(player),
                word = Arg::card_text(if word == 0 { &a } else { &b }),
                card = s.name_arg(object)
            ));
        }
        s.object_mut(object)
            .expect("found above")
            .words_chosen
            .push((player, word));
        return Ok(());
    }
    // Rule 614.12a: "choose left or right".
    if kind == EnterChoiceKind::Direction {
        use crate::object::Direction;
        let direction = match option {
            Some(0) => Direction::Left,
            Some(1) => Direction::Right,
            _ => return Err(bad(crate::i18n::msg!("errors-choose-0-or-1"))),
        };
        s.object_mut(object)
            .ok_or(InvalidAction::NoSuchObject(object))?
            .chosen_direction = Some(direction);
        s.log(msg!(
            "log-chooses-direction-for",
            player = s.player_arg(s.object(object).unwrap().controller),
            direction = direction.key(),
            card = s.name_arg(object)
        ));
        return Ok(());
    }
    // Rule 607.2f: "choose odd or even".
    if kind == EnterChoiceKind::OddOrEven {
        let p = match option {
            Some(0) => 0,
            Some(1) => 1,
            _ => return Err(bad(crate::i18n::msg!("errors-odd-even-answer"))),
        };
        s.object_mut(object)
            .ok_or(InvalidAction::NoSuchObject(object))?
            .chosen_parity = Some(p);
        s.log(msg!(
            "log-chooses-parity-for",
            player = s.player_arg(s.object(object).unwrap().controller),
            parity = if p == 0 { "even" } else { "odd" },
            card = s.name_arg(object)
        ));
        return Ok(());
    }
    // Rules 607.2g / 119.4: "pay any amount of life", up to your life total.
    if let EnterChoiceKind::PayAnyLife | EnterChoiceKind::PayLifeUpTo { .. } = kind {
        let controller = s
            .object(object)
            .ok_or(InvalidAction::NoSuchObject(object))?
            .controller;
        let n = option.ok_or_else(|| bad(crate::i18n::msg!("errors-choose-life-amount")))? as i32;
        if n > most_life_to_pay(s, controller, kind) as i32 {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-cant-pay-life", life = n),
            });
        }
        crate::engine::damage::pay_life(s, controller, n);
        s.object_mut(object).unwrap().life_paid_on_entry = Some(n as u32);
        s.log(msg!(
            "log-pays-life",
            player = s.player_arg(controller),
            amount = n
        ));
        return Ok(());
    }
    // Rule 208.2b: the chosen characteristics become the permanent's own
    // (its copiable values, 707.2). The ability stays: a copy that enters
    // makes the choice anew, and one that applies as it's turned face up
    // too (708.11) applies then; this pass has made its choice.
    if let EnterChoiceKind::Becomes { options } = kind {
        let obj = s
            .object_mut(object)
            .ok_or(InvalidAction::NoSuchObject(object))?;
        let chosen = option.filter(|i| *i < options as usize).and_then(|i| {
            obj.card.abilities.iter().find_map(|a| match a {
                Ability::Static(st) => match st.as_enters() {
                    StaticAbility::AsEntersBecomes { options, .. } => options.get(i).cloned(),
                    _ => None,
                },
                _ => None,
            })
        });
        let Some(c) = chosen else {
            return Err(bad(crate::i18n::msg!(
                "errors-choose-option-range",
                max = options.saturating_sub(1)
            )));
        };
        // Rule 400.7: anywhere else it's the printed card again.
        if obj.original_card.is_none() {
            obj.original_card = Some(obj.card.clone());
        }
        if let Some(e) = s.entering.iter_mut().find(|e| e.object == object) {
            e.becomes_chosen = true;
        }
        let obj = s.object_mut(object).expect("exists");
        let card = std::sync::Arc::make_mut(&mut obj.card);
        if let Some((p, t)) = c.set_base_pt {
            card.power = Some(p);
            card.toughness = Some(t);
        }
        for t in &c.add_types {
            if !card.types.contains(t) {
                card.types.push(*t);
            }
        }
        for st in &c.add_subtypes {
            if !card.subtypes.contains(st) {
                card.subtypes.push(st.clone());
            }
        }
        card.abilities.extend(c.add_abilities.iter().cloned());
        crate::mechanics::merge::became_a_copy(obj);
        s.log(msg!(
            "log-becomes-option",
            card = s.name_arg(object),
            option = option.unwrap_or(0)
        ));
        return Ok(());
    }
    let color = option.and_then(|i| crate::mana::Color::ALL.get(i).copied());
    // Rule 614.12a: a choice among listed answers (or every card type /
    // basic land type) must be one of them.
    let own = entry_abilities(s, object);
    let among = s
        .object(object)
        .map(|o| {
            own.iter().find_map(|a| match a {
                Ability::Static(StaticAbility::AsEntersChoose {
                    kind: k,
                    among,
                    among_opponents_hands,
                    ..
                }) if *k == kind => Some(if *among_opponents_hands {
                    // The cards revealed as it entered, still in the hands.
                    let revealed: Vec<ObjectId> = s
                        .opponents(o.controller)
                        .into_iter()
                        .flat_map(|p| s.player(p).hand.clone())
                        .collect();
                    names_among(s, &revealed, kind)
                } else {
                    enter_choice_options(o, kind, among)
                }),
                Ability::Static(StaticAbility::AsEntersChooseSharedCardType { of })
                    if kind == EnterChoiceKind::CardType =>
                {
                    Some(shared_card_types(s, object, of))
                }
                _ => None,
            })
        })
        .unwrap_or_default()
        .unwrap_or_default();
    let unlisted = match (&name, kind, color) {
        (Some(n), ..) => !among.iter().any(|a| a.eq_ignore_ascii_case(n.trim())),
        (None, EnterChoiceKind::Color, Some(c)) => !c.is_named_among(&among),
        _ => false,
    };
    if !among.is_empty() && unlisted {
        let names: Vec<String> = among
            .iter()
            .map(|a| {
                if matches!(
                    kind,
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
                ) {
                    crate::i18n::card_name(a)
                } else {
                    crate::i18n::subtype(a)
                }
            })
            .collect();
        return Err(bad(crate::i18n::msg!(
            "errors-choose-one-of",
            options = crate::queries::describe::or_list(&names)
        )));
    }
    // Rule 201.4: a card name, judged before the object changes.
    let card_name = match (&name, kind.is_card_name()) {
        (Some(n), true) => Some(chosen_card_name(s, &kind, n)?),
        _ => None,
    };
    // Rule 607.2d: "two abilities from among ..." has an option for each
    // combination; an anchor word is one of two (614.12c).
    let options = s
        .object(object)
        .and_then(|o| o.card.abilities_to_choose())
        .map_or(2, <[_]>::len);
    let Some(obj) = s.object_mut(object) else {
        return Err(InvalidAction::NoSuchObject(object));
    };
    match (kind, name, color) {
        // Rule 205.2a: a card type.
        (EnterChoiceKind::CardType, Some(n), _) => {
            let Some(t) = crate::card::CardType::named(&n) else {
                return Err(bad(crate::i18n::msg!(
                    "errors-not-card-type",
                    name = n.as_str()
                )));
            };
            obj.chosen_card_type = Some(t);
        }
        // Rule 305.6: one of the five basic land types.
        (EnterChoiceKind::BasicLandType, Some(n), _) => {
            let Some(t) = ["Plains", "Island", "Swamp", "Mountain", "Forest"]
                .into_iter()
                .find(|t| t.eq_ignore_ascii_case(n.trim()))
            else {
                return Err(bad(crate::i18n::msg!(
                    "errors-not-basic-land-type",
                    name = n.as_str()
                )));
            };
            obj.chosen_creature_type = Some(t.to_string());
        }
        // Rule 205.3i: any land type.
        (EnterChoiceKind::LandType, Some(n), _) => {
            let Some(t) = crate::subtypes::land_type_named(&n) else {
                return Err(bad(crate::i18n::msg!(
                    "errors-not-land-type",
                    name = n.as_str()
                )));
            };
            obj.chosen_creature_type = Some(t.to_string());
        }
        (EnterChoiceKind::SecondBasicLandType, Some(n), _) => {
            let Some(t) = crate::subtypes::land_type_named(&n).filter(|t| {
                crate::subtypes::basic_land_mana(t).is_some()
                    && obj.chosen_creature_type.as_deref() != Some(*t)
            }) else {
                return Err(bad(crate::i18n::msg!(
                    "errors-not-other-basic-land-type",
                    name = n.as_str()
                )));
            };
            obj.second_chosen_type = Some(t.to_string());
        }
        // Rule 205.3j: one of the planeswalker types.
        (EnterChoiceKind::PlaneswalkerType, Some(n), _) => {
            let Some(t) = crate::subtypes::planeswalker_type_named(&n) else {
                return Err(bad(crate::i18n::msg!(
                    "errors-not-planeswalker-type",
                    name = n.as_str()
                )));
            };
            obj.chosen_creature_type = Some(t.to_string());
        }
        // Rule 205.3e: exactly one existing creature type.
        (EnterChoiceKind::CreatureType, Some(n), _) => {
            let Some(t) = crate::subtypes::creature_type_named(&n) else {
                return Err(bad(crate::i18n::msg!(
                    "errors-not-creature-type-quoted",
                    name = n.as_str()
                )));
            };
            obj.chosen_creature_type = Some(t.to_string());
        }
        (
            EnterChoiceKind::CardName
            | EnterChoiceKind::NonlandCardName
            | EnterChoiceKind::LandCardName
            | EnterChoiceKind::CreatureCardName
            | EnterChoiceKind::ArtifactCardName
            | EnterChoiceKind::NonbasicLandCardName
            | EnterChoiceKind::NotBasicLandCardName
            | EnterChoiceKind::NonartifactNonlandCardName
            | EnterChoiceKind::NoncreatureNonlandCardName,
            Some(_),
            _,
        ) => obj
            .earlier_chosen_names
            .extend(std::mem::replace(&mut obj.chosen_name, card_name)),
        (EnterChoiceKind::SecondCardName, Some(_), _) => obj.second_chosen_name = card_name,
        // Rule 105.4: one of the five colors (an index into `Color::ALL`).
        (EnterChoiceKind::Color, _, Some(c)) => obj.chosen_color = Some(c),
        (EnterChoiceKind::Color, ..) => {
            return Err(bad(crate::i18n::msg!("errors-choose-color-index")));
        }
        // Rule 105.1: "two colors" are two different ones.
        (EnterChoiceKind::SecondColor, _, Some(c)) if obj.chosen_color != Some(c) => {
            obj.second_chosen_color = Some(c)
        }
        (EnterChoiceKind::SecondColor, ..) => {
            return Err(bad(crate::i18n::msg!("errors-choose-another-color")));
        }
        (EnterChoiceKind::AnchorWord, _, _) if option.is_some_and(|i| i < options) => {
            obj.chosen_anchor = option;
        }
        (EnterChoiceKind::AnchorWord, ..) if options != 2 => {
            return Err(bad(crate::i18n::msg!(
                "errors-choose-0-to-max",
                max = options - 1
            )));
        }
        (EnterChoiceKind::AnchorWord, ..) => {
            return Err(bad(crate::i18n::msg!("errors-choose-0-or-1")));
        }
        _ => return Err(bad(crate::i18n::msg!("errors-choose-non-empty-name"))),
    }
    // What was chosen, as `log-chooses-for` selects its words.
    let what = match kind {
        EnterChoiceKind::CreatureType => "creature-type",
        EnterChoiceKind::CardType => "card-type",
        EnterChoiceKind::BasicLandType | EnterChoiceKind::SecondBasicLandType => "basic-land-type",
        EnterChoiceKind::LandType => "land-type",
        EnterChoiceKind::PlaneswalkerType => "planeswalker-type",
        EnterChoiceKind::Color | EnterChoiceKind::SecondColor => "color",
        EnterChoiceKind::CardName => "card-name",
        EnterChoiceKind::NonlandCardName => "nonland-card-name",
        EnterChoiceKind::LandCardName => "land-card-name",
        EnterChoiceKind::CreatureCardName => "creature-card-name",
        EnterChoiceKind::ArtifactCardName => "artifact-card-name",
        EnterChoiceKind::NonbasicLandCardName => "nonbasic-land-card-name",
        EnterChoiceKind::NotBasicLandCardName | EnterChoiceKind::SecondCardName => {
            "not-basic-land-card-name"
        }
        EnterChoiceKind::NonartifactNonlandCardName => "nonartifact-nonland-card-name",
        EnterChoiceKind::NoncreatureNonlandCardName => "noncreature-nonland-card-name",
        EnterChoiceKind::AnchorWord => "mode",
        EnterChoiceKind::PayLifeOrEnterTapped(_)
        | EnterChoiceKind::Becomes { .. }
        | EnterChoiceKind::PayAnyLife
        | EnterChoiceKind::PayLifeUpTo { .. }
        | EnterChoiceKind::BeholdOrEnterTapped
        | EnterChoiceKind::MayEnterTapped
        | EnterChoiceKind::Riot
        | EnterChoiceKind::Tribute(_)
        | EnterChoiceKind::Unleash
        | EnterChoiceKind::AttackTarget
        | EnterChoiceKind::Counter
        | EnterChoiceKind::Player
        | EnterChoiceKind::Opponent
        | EnterChoiceKind::SecretOpponent
        | EnterChoiceKind::Number { .. }
        | EnterChoiceKind::WordOfEachPlayer
        | EnterChoiceKind::OddOrEven
        | EnterChoiceKind::Direction => {
            unreachable!("answered above")
        }
    };
    s.log(msg!(
        "log-chooses-for",
        player = s.player_arg(s.object(object).unwrap().controller),
        what = what,
        card = s.name_arg(object)
    ));
    Ok(())
}

/// Rule 119.4: the most life `player` may pay for this as-enters choice: what
/// they have, and no more than the choice allows.
pub(crate) fn most_life_to_pay(s: &GameState, player: PlayerId, kind: EnterChoiceKind) -> u32 {
    let life = s.player(player).life.max(0) as u32;
    match kind {
        EnterChoiceKind::PayLifeUpTo { max } => life.min(max),
        _ => life,
    }
}

/// Rule 616.1b: the effects changing whose control a creature enters under
/// ("if a creature would enter under an opponent's control, it enters
/// under your control instead") are applied first, before those modifying
/// how it enters, which then see its new controller. Among several, the
/// controller it would have entered under chooses the order (616.1b, then
/// 616.1e's default and override, `replacement::apply_all`); each applies
/// once (614.5), so the last one applied decides.
pub(super) fn entering_controller(
    s: &mut GameState,
    id: ObjectId,
    controller: PlayerId,
) -> PlayerId {
    fn taken(st: &StaticAbility) -> Option<&ObjectFilter> {
        match st {
            StaticAbility::Replace {
                event: ProposedEvent::Enters { what },
                instead: Instead::EntersUnderYourControl,
            } => Some(what),
            _ => None,
        }
    }
    if !replacement::could_apply(s, None, &|st| taken(st).is_some()) {
        return controller;
    }
    // As it's called on the battlefield.
    let name = AsItEnters::about_to(s, id, controller).there().name_arg(id);
    let mut to = controller;
    replacement::apply_all(
        s,
        &mut to,
        controller,
        Target::Object(id),
        |_, _| msg!("replacement-event-enters", card = name.clone()),
        |s, to| {
            AsItEnters::about_to(s, id, *to)
                .changed_by(taken)
                .into_iter()
                .filter(|(src, ..)| src.controller != *to)
                .map(|(src, index, _)| {
                    let by = src.controller;
                    let label = msg!(
                        "replacement-label-enters-under-control",
                        player = s.player_arg(by)
                    );
                    Applicable::new(EffectId::Static(src.id, index), src.timestamp, label, by)
                })
                .collect()
        },
        |s, to, p| {
            s.log(msg!(
                "log-enters-under-control",
                card = name.clone(),
                player = s.player_arg(p)
            ));
            *to = p;
        },
    );
    to
}
