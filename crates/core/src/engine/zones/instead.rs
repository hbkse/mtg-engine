//! What happens instead of a card's going where it would (rule 614).

use super::{
    carry_to_permanent, entering_controller, entering_copy, move_object, push_to_zone_list,
    remove_from_zone_list, remove_object, shuffle_library_because, waits_no_more, zone_list_mut,
};
use crate::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use crate::engine::ask::{Shown, ask};
use crate::engine::asker::Asker;
use crate::engine::entering::AsItEnters;
use crate::engine::replacement;
use crate::engine::replacement::{Applicable, EffectId};
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::object::{CounterKind, GameObject};
use crate::state::{
    ArrivalPlace, ContinuousEffectKind, Decision, Duration, EnteringChoice, GameState,
};
use crate::target::{ObjectFilter, Target};
use crate::zone::Zone;

/// The rest of the replacement effects that sent `id`, now where it went,
/// there instead of to a graveyard.
pub(super) fn sent_elsewhere(
    s: &mut GameState,
    id: ObjectId,
    counters: Vec<(CounterKind, u32)>,
    exiled_with: ExiledWith,
    follows: ThenFollows,
) {
    // Rule 122.6: the counters it's exiled with.
    if let Some(o) = s.object_mut(id) {
        for (kind, n) in counters {
            *o.counters.entry(kind).or_insert(0) += n;
        }
    }
    // Rule 607.2b: exiled by a replacement effect "with" its source, then
    // the rest of that effect.
    if let Some((src, controller, then)) = exiled_with {
        if let Some(o) = s.object_mut(src) {
            o.exiled_with.push(id);
        }
        if let Some(then) = then {
            let ctx = crate::state::ResolutionContext::new(controller, src);
            crate::engine::resolve::execute(s, &then, &ctx);
        }
    }
    for (then, src, controller) in follows {
        let mut ctx = crate::state::ResolutionContext::new(controller, src);
        ctx.roles = crate::state::Roles::about(Target::Object(id));
        crate::engine::resolve::execute(s, &then, &ctx);
    }
}

/// Rule 731.3e: where a replacement effect that applies to a "card" being
/// put into a graveyard, without including tokens, sends the cards of a
/// merged permanent that's a token.
pub(super) struct GoesElsewhere {
    pub(super) to: Zone,
    pub(super) library_bottom: bool,
    /// The player whose library is shuffled, and the replacement's
    /// controller, who causes it.
    pub(super) shuffled: Option<(PlayerId, PlayerId)>,
    pub(super) exiled_with: ExiledWith,
    pub(super) counters: Vec<(CounterKind, u32)>,
    pub(super) follows: ThenFollows,
}

impl GoesElsewhere {
    /// Rule 401.4: the place in a library their owner orders them in.
    pub(super) fn place(&self) -> Option<ArrivalPlace> {
        match (self.to, self.library_bottom, self.shuffled) {
            (Zone::Library(_), true, None) => Some(ArrivalPlace::LibraryBottom),
            (Zone::Library(_), false, None) => Some(ArrivalPlace::LibraryTop),
            _ => None,
        }
    }
}

/// `GoesElsewhere` for the permanent `id` being put into a graveyard; `None`
/// when its cards go with it.
pub(super) fn cards_go_elsewhere(
    s: &mut GameState,
    id: ObjectId,
    chosen: &[EffectId],
) -> Option<GoesElsewhere> {
    let o = s.object(id)?;
    if !o.card.is_token || !o.any_component(|c| !c.is_token) {
        return None;
    }
    let (owner, affected) = (o.owner, o.controller);
    // Judged as the nontoken permanent it would be with a card on top.
    let mut as_card = s.clone();
    if let Some(o) = as_card.object_mut(id) {
        std::sync::Arc::make_mut(&mut o.card).is_token = false;
    }
    let graveyard = Zone::Graveyard(owner);
    let about_cards = |a: &Applicable<GraveyardReplacement>| {
        let EffectId::Static(src, index) = a.id else {
            return false;
        };
        matches!(s.ability_list(src).get(index), Some(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard { what },
            ..
        })) if what.has(&crate::target::Predicate::Card))
    };
    let applicable: Vec<_> = graveyard_replacements(&as_card, id, graveyard, chosen)
        .into_iter()
        .filter(about_cards)
        .collect();
    if applicable.is_empty() {
        return None;
    }
    let mut dest: GraveyardOutcome = ((graveyard, false, None), None, vec![]);
    let mut follows: ThenFollows = vec![];
    crate::engine::replacement::apply_all(
        s,
        &mut dest,
        affected,
        Target::Object(id),
        |s, _| {
            msg!(
                "replacement-event-put-into-graveyard",
                card = s.name_arg(id)
            )
        },
        |_, dest| match dest.0.0 {
            Zone::Graveyard(_) => applicable.clone(),
            _ => vec![],
        },
        |s, dest, one| apply_graveyard_instead(s, id, owner, dest, &mut follows, one),
    );
    let ((to, library_bottom, shuffled), exiled_with, counters) = dest;
    (to != graveyard).then_some(GoesElsewhere {
        to,
        library_bottom,
        shuffled,
        exiled_with,
        counters,
        follows,
    })
}

/// Rules 608.3d / 731.2b: the mutating creature spell `spell` leaves the
/// stack to become part of the permanent `host`, which isn't entering:
/// effects on the spell go on applying to the permanent (702.140f). Returns
/// the spell as it was.
pub(crate) fn spell_merges(
    s: &mut GameState,
    spell: ObjectId,
    host: ObjectId,
) -> Option<crate::shared::Shared<GameObject>> {
    let characteristics = s.characteristics_arc(spell)?;
    let old = s.objects.remove(&spell)?;
    remove_from_zone_list(s, spell, old.zone);
    crate::visibility::spell_left_stack(s, spell);
    carry_to_permanent(s, spell, host);
    // Rules 113.7a / 608.2h: it's judged by how it last existed.
    let mut snapshot = old.clone();
    snapshot.card = characteristics;
    snapshot.copiable_as_it_left = Some(old.card.clone());
    s.last_known.insert(spell, snapshot);
    // Rules 611.2e / 702.140f: what the permanent "is" as the spell
    // becomes one.
    let (with, others) = std::mem::take(&mut s.entering_with)
        .into_iter()
        .partition(|(o, _)| *o == spell);
    s.entering_with = others;
    apply_entering_with(s, host, with);
    Some(old)
}

/// Rule 611.2e: an effect that says the permanent "is" something as it's put
/// onto the battlefield applies as it enters. Rule 613.7n: its timestamp
/// comes after the permanent's own (so after its own static abilities'
/// effects).
pub(super) fn apply_entering_with(
    s: &mut GameState,
    permanent: ObjectId,
    with: Vec<(ObjectId, crate::effect::CharacteristicChanges)>,
) {
    for (_, changes) in with {
        let timestamp = s.next_timestamp;
        s.next_timestamp += 1;
        let origin = s.resolving_origin();
        s.continuous_effects.push(crate::state::ContinuousEffect {
            origin,
            kind: ContinuousEffectKind::Characteristics(changes),
            affected: vec![permanent],
            duration: Duration::Permanent,
            timestamp,
            key: None,
        });
    }
}

/// What becomes of a permanent that doesn't enter after all.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum InsteadOfEntering {
    /// It's put into its owner's graveyard.
    Graveyard,
    /// It's exiled.
    Exile,
    /// Its owner shuffles it into their library, as an effect this player
    /// controls says (`GameEvent::Shuffled::cause`).
    Library(PlayerId),
    /// Rule 303.4g: it remains where it was, unless that's the stack (then
    /// it's put into the graveyard).
    Stays,
}

/// Rule 614.1a: the permanent `id`, waiting to enter (`GameState::
/// entering`), goes elsewhere `instead` (`mechanics::enters_only_if`): it
/// was never on the battlefield, so it goes there from the zone it was in.
/// A token ceases to exist (704.5d).
pub(crate) fn never_entered(s: &mut GameState, id: ObjectId, instead: InsteadOfEntering) {
    let waited = s.entering.iter().position(|e| e.object == id);
    let waited = waited.map(|i| s.entering.remove(i));
    let (zone_was, entered_with) =
        waited.map_or_else(Default::default, |e| (e.zone_was, e.entered_with));
    goes_elsewhere(s, id, &zone_was, instead);
    waits_no_more(s, id, &entered_with);
}

/// Puts `id` where it goes instead of entering. `zone_was`: the zone it was
/// in, as it was then.
fn goes_elsewhere(
    s: &mut GameState,
    id: ObjectId,
    zone_was: &[ObjectId],
    instead: InsteadOfEntering,
) {
    let from = s
        .object(id)
        .filter(|o| !o.card.is_token)
        .and_then(|o| o.entered_from);
    let Some(from) = from else {
        remove_object(s, id);
        return;
    };
    remove_from_zone_list(s, id, Zone::Battlefield);
    push_to_zone_list(s, id, from, false);
    if let Some(o) = s.object_mut(id) {
        o.zone = from;
        o.entered_from = None;
        o.put_by = None;
        o.controller = o.owner;
        o.base_controller = None;
        if let Some(own) = o.original_card.take() {
            o.card = own;
        }
    }
    let remains = match instead {
        InsteadOfEntering::Graveyard => matches!(from, Zone::Graveyard(_)),
        InsteadOfEntering::Stays => from != Zone::Stack,
        InsteadOfEntering::Exile | InsteadOfEntering::Library(_) => false,
    };
    if remains {
        never_left(s, id, from, zone_was);
        return;
    }
    let owner = s.object(id).map_or(PlayerId(0), |o| o.owner);
    match instead {
        InsteadOfEntering::Exile => {
            move_object(s, id, Zone::Exile);
        }
        InsteadOfEntering::Library(by) => {
            move_object(s, id, Zone::Library(owner));
            shuffle_library_because(s, owner, Some(by));
        }
        InsteadOfEntering::Graveyard | InsteadOfEntering::Stays => {
            move_object(s, id, Zone::Graveyard(owner));
        }
    }
}

/// Rule 400.7: the card `id`, back in the zone it was being put onto the
/// battlefield from, never changed zones: it's the object it was there,
/// without what it was told to enter with, and where it was among the cards
/// that were there (`was`, in the zone's order; 404.2), whichever of them
/// are left; what was put into a graveyard since is above them.
fn never_left(s: &mut GameState, id: ObjectId, zone: Zone, was: &[ObjectId]) {
    let Some(prev) = s.object(id).and_then(|o| o.former_id()) else {
        return;
    };
    // As it last existed there, or, when it died this turn, apart from how
    // it was on the battlefield (`move_object`).
    let as_it_was = match s.last_known_off_battlefield.remove(&prev) {
        Some(o) => o,
        None => match s.last_known.remove(&prev) {
            Some(o) => o,
            None => return,
        },
    };
    let Some(now) = s.objects.remove(&id) else {
        return;
    };
    remove_from_zone_list(s, id, zone);
    s.objects.insert(prev, as_it_was);
    if let Some(cards) = zone_list_mut(s, zone) {
        let below: Vec<ObjectId> = was.iter().copied().take_while(|c| *c != prev).collect();
        let place = cards
            .iter()
            .rposition(|c| below.contains(c))
            .map_or(0, |i| i + 1);
        cards.insert(place, prev);
    }
    if let Some(o) = s.object_mut(prev) {
        o.card = now.card.clone();
        o.flipped = false;
        o.played_enters_tapped = false;
        o.land_played_by = None;
        o.put_by = None;
        o.put_onto_battlefield_tapped = false;
        o.put_onto_battlefield_enchanting = None;
        o.put_onto_battlefield_with.clear();
        o.put_onto_battlefield_with_if.clear();
        o.enters_attacking = None;
    }
    // Everyone saw which card it is.
    let everyone: Vec<PlayerId> = s.players_in_game().collect();
    crate::visibility::learn(s, prev, &everyone);
}

/// Whether the arriving permanent `id` might not enter after all, once
/// asked (`mechanics::enters_only_if`): it has such an ability, or may
/// enter as a copy of something that does.
pub(super) fn may_be_turned_away(s: &GameState, id: ObjectId) -> bool {
    crate::mechanics::enters_only_if::has(s, id)
        || s.object(id)
            .is_some_and(|o| o.face_down_as.is_none() && entering_copy(s, o).is_some())
}

/// Rule 614.1a: where `id`, about to enter the battlefield under
/// `controller`'s control, goes instead by an "if [filter] would enter,
/// [exile it / its owner shuffles it into their library] instead" effect
/// (`Instead::Exile`, `Instead::ShuffleIntoLibrary`), its own ("if this
/// creature would enter and it wasn't cast, exile it instead") or another's,
/// or `None` if it does enter.
pub(super) fn instead_of_entering(
    s: &mut GameState,
    id: ObjectId,
    controller: PlayerId,
) -> Option<(Zone, PlayerId)> {
    if !replacement::could_apply(s, Some(id), &|st| keeps_from_entering(st).is_some()) {
        return None;
    }
    // Rule 616.1b: under whose control it would enter comes first.
    let controller = entering_controller(&mut s.clone(), id, controller);
    let effects = goes_instead(&AsItEnters::about_to(s, id, controller), id);
    sent(s, id, controller, effects)
}

/// The same for a permanent that became a copy as it enters: which effects
/// apply is judged again on what it became (rules 614.12, 616.1c).
pub(crate) fn copy_goes_instead(
    s: &mut GameState,
    entering: &EnteringChoice,
) -> Option<(Zone, PlayerId)> {
    let id = entering.object;
    let copy = s.object(id).filter(|o| o.original_card.is_some())?;
    let controller = copy.controller;
    if !replacement::could_apply(s, None, &|st| keeps_from_entering(st).is_some()) {
        return None;
    }
    let effects = goes_instead(&AsItEnters::of(s, id), id);
    sent(s, id, controller, effects)
}

/// "If [filter] would enter, [exile it / its owner shuffles it into their
/// library] instead" (rule 614.1a).
fn keeps_from_entering(st: &StaticAbility) -> Option<&ObjectFilter> {
    match st {
        StaticAbility::Replace {
            event: ProposedEvent::Enters { what },
            instead: Instead::Exile | Instead::ShuffleIntoLibrary,
        } => Some(what),
        _ => None,
    }
}

/// The effects that send `id` elsewhere instead of letting it enter: where,
/// and who controls each.
fn goes_instead(entry: &AsItEnters, id: ObjectId) -> Vec<Applicable<(Zone, PlayerId)>> {
    let Some(owner) = entry.there().object(id).map(|o| o.owner) else {
        return vec![];
    };
    entry
        .changed_by(keeps_from_entering)
        .into_iter()
        .map(|(src, index, st)| {
            let to = match st {
                StaticAbility::Replace {
                    instead: Instead::Exile,
                    ..
                } => Zone::Exile,
                _ => Zone::Library(owner),
            };
            Applicable::of_static(src, index, (to, src.controller))
        })
        .collect()
}

/// Applies the `effects` sending `id` elsewhere. Rule 616.1: once one has,
/// the others no longer apply.
fn sent(
    s: &mut GameState,
    id: ObjectId,
    controller: PlayerId,
    effects: Vec<Applicable<(Zone, PlayerId)>>,
) -> Option<(Zone, PlayerId)> {
    let mut goes: Option<(Zone, PlayerId)> = None;
    replacement::apply_all(
        s,
        &mut goes,
        controller,
        Target::Object(id),
        |s, _| msg!("replacement-event-would-enter", card = s.name_arg(id)),
        |_, goes| match goes {
            Some(_) => vec![],
            None => effects.clone(),
        },
        |s, goes, to| {
            let card = s.name_arg(id);
            s.log(match to.0 {
                Zone::Exile => msg!("log-exiled-instead-of-entering", card = card),
                _ => msg!("log-shuffled-instead", card = card),
            });
            *goes = Some(to);
        },
    );
    goes
}

/// The replacement effects that would modify `id` being put into a
/// graveyard (`to`), of the optional ones those `chosen`; none once it is
/// headed elsewhere.
type GraveyardReplacement = (Instead, ObjectId, PlayerId);

pub(super) fn graveyard_replacements(
    s: &GameState,
    id: ObjectId,
    to: Zone,
    chosen: &[EffectId],
) -> Vec<Applicable<GraveyardReplacement>> {
    let Zone::Graveyard(_) = to else {
        return vec![];
    };
    let Some(obj) = s.object(id) else {
        return vec![];
    };
    let mut out = vec![];
    // Rule 122.1h: one or more finality counters create a single
    // replacement effect: "If this permanent would be put into a graveyard
    // from the battlefield, exile it instead."
    let finality = crate::object::CounterKind::finality();
    if obj.is_on_battlefield() && obj.counter(&finality) > 0 {
        out.push(Applicable {
            id: EffectId::Finality(id),
            timestamp: obj.counter_timestamp(&finality),
            label: msg!("replacement-label-finality-counter"),
            kind: (Instead::Exile, id, obj.controller),
            side_effects: false,
        });
    }
    for (src, index, instead) in graveyard_statics(s, id) {
        // Rules 614.1a / 616.1: "you may [...] instead" applies only as its
        // controller chose.
        let instead = match instead {
            Instead::Optional(inner) => {
                if !chosen.contains(&EffectId::Static(src.id, index)) {
                    continue;
                }
                *inner
            }
            other => other,
        };
        // Revealing the card (701.20a) is more than changing the event.
        let reveals = matches!(instead, Instead::Reveal(_));
        out.push(
            Applicable::of_static(src, index, (instead, src.id, src.controller))
                .with_side_effects(reveals),
        );
    }
    out
}

/// The outcome of a zone change headed for a graveyard, as replacement
/// effects make it: where it goes (zone, the bottom of a library, the
/// player whose library is shuffled and the replacement's controller), what
/// it's exiled with (rule 614.14), the counters it's exiled with (122.6).
pub(super) type ExiledWith = Option<(ObjectId, PlayerId, Option<Box<crate::effect::Effect>>)>;
pub(super) type GraveyardOutcome = (
    (Zone, bool, Option<(PlayerId, PlayerId)>),
    ExiledWith,
    Vec<(CounterKind, u32)>,
);

/// What follows a permanent going elsewhere than to a graveyard
/// (`Instead::Then`): the effect, its source and controller.
pub(super) type ThenFollows = Vec<(Box<crate::effect::Effect>, ObjectId, PlayerId)>;

/// Whether `instead` is a replacement of being put into a graveyard this
/// engine follows (`apply_graveyard_instead`).
fn graveyard_instead_supported(instead: &Instead) -> bool {
    match instead {
        Instead::Exile
        | Instead::ExileWithCounters(_)
        | Instead::ShuffleIntoLibrary
        | Instead::PutOnTopOfLibrary
        | Instead::PutOnBottomOfLibrary
        | Instead::ReturnToHand
        | Instead::ExileWithSource(_) => true,
        Instead::Optional(inner) | Instead::Reveal(inner) | Instead::Then(inner, _) => {
            graveyard_instead_supported(inner)
        }
        _ => false,
    }
}

/// The static abilities replacing `id` being put into a graveyard (rule
/// 614.1a): each with its source, its index among the source's abilities
/// and what happens instead. Rules 614.4 / 603.2c: a permanent leaving at
/// the same time as others still has the abilities it had before the
/// first of them left (a granted "if this permanent would be put into a
/// graveyard" whose granting permanent left first, Pulmonic Sliver's
/// ruling).
fn graveyard_statics(s: &GameState, id: ObjectId) -> Vec<(&GameObject, usize, Instead)> {
    let mut statics = replacement::static_replacements(s, Some(id), |e| {
        matches!(e, ProposedEvent::PutIntoGraveyard { .. })
    });
    if let Some(obj) = s.object(id).filter(|o| o.is_on_battlefield())
        && let Some(before) = crate::engine::history::as_before_departures(s, id)
    {
        for (i, a) in before.abilities.iter().enumerate() {
            if let Ability::Static(st @ StaticAbility::Replace { .. }) = a
                && !statics.iter().any(|(src, j, _)| src.id == id && *j == i)
            {
                statics.push((obj, i, st.clone()));
            }
        }
    }
    statics
        .into_iter()
        .filter_map(|(src, index, st)| match st {
            StaticAbility::Replace {
                event: ProposedEvent::PutIntoGraveyard { what },
                instead,
            } if graveyard_instead_supported(&instead)
                // Rules 614.1a / 700.4: judged where the object is, by the
                // filter's zone: "if [a creature] would die" is about a
                // permanent (not a card discarded from a hand); "from
                // anywhere" is a filter of any zone.
                && crate::engine::targets::object_matches(
                    s,
                    &what,
                    id,
                    Asker::new(src.controller, Some(src.id)),
                ) =>
            {
                Some((src, index, instead))
            }
            _ => None,
        })
        .collect()
}

/// Rules 614.1a / 616.1: of the optional replacements ("you may [...]
/// instead") that would apply to `id` being put into a graveyard, those the
/// controller of each (the effect's "you") chooses to apply, asked before
/// the action.
pub(super) fn optional_replacements_chosen(s: &mut GameState, id: ObjectId) -> Vec<EffectId> {
    let found: Vec<(EffectId, PlayerId, Instead)> = graveyard_statics(s, id)
        .into_iter()
        .filter_map(|(src, index, instead)| match instead {
            Instead::Optional(inner) => {
                Some((EffectId::Static(src.id, index), src.controller, *inner))
            }
            _ => None,
        })
        .collect();
    let mut chosen = vec![];
    for (effect, player, inner) in found {
        let name = s
            .characteristics_arc(id)
            .map_or_else(String::new, |c| c.name.clone());
        let question = Decision::OptionalReplacement {
            player,
            object: id,
            name: name.clone(),
            instead: Box::new(inner),
        };
        let answer = ask(s, question, Shown::BeforeTheAction, |_, answer| {
            crate::engine::ask::yes_or_no(answer)
        });
        let Some(applies) = answer else {
            continue;
        };
        let (player, card) = (s.player_arg(player), crate::i18n::Arg::name(&name));
        s.log(match applies {
            true => msg!(
                "log-optional-replacement-applied",
                player = player,
                card = card
            ),
            false => msg!(
                "log-optional-replacement-declined",
                player = player,
                card = card
            ),
        });
        if applies {
            chosen.push(effect);
        }
    }
    chosen
}

/// Rule 614.1a: `id`, owned by `owner`, would be put into a graveyard;
/// `instead` (from `src`, controlled by `controller`) sends it elsewhere.
pub(super) fn apply_graveyard_instead(
    s: &mut GameState,
    id: ObjectId,
    owner: PlayerId,
    dest: &mut GraveyardOutcome,
    follows: &mut ThenFollows,
    (instead, src, controller): (Instead, ObjectId, PlayerId),
) {
    match instead {
        Instead::Exile => {
            s.log(msg!("log-exiled-instead", card = s.name_arg(id)));
            *dest = ((Zone::Exile, false, None), None, vec![]);
        }
        // Rule 614.14: exiled "with" the source, for its linked ability.
        Instead::ExileWithSource(then) => {
            s.log(msg!("log-exiled-instead", card = s.name_arg(id)));
            *dest = (
                (Zone::Exile, false, None),
                Some((src, controller, then)),
                vec![],
            );
        }
        // Rules 614.1a / 122.6: exiled with counters on it.
        Instead::ExileWithCounters(counters) => {
            s.log(msg!("log-exiled-instead", card = s.name_arg(id)));
            *dest = ((Zone::Exile, false, None), None, counters);
        }
        Instead::ShuffleIntoLibrary => {
            s.log(msg!("log-shuffled-instead", card = s.name_arg(id)));
            *dest = (
                (Zone::Library(owner), true, Some((owner, controller))),
                None,
                vec![],
            );
        }
        Instead::PutOnTopOfLibrary => {
            s.log(msg!("log-top-of-library-instead", card = s.name_arg(id)));
            *dest = ((Zone::Library(owner), false, None), None, vec![]);
        }
        Instead::PutOnBottomOfLibrary => {
            s.log(msg!("log-bottom-of-library-instead", card = s.name_arg(id)));
            *dest = ((Zone::Library(owner), true, None), None, vec![]);
        }
        Instead::ReturnToHand => {
            s.log(msg!("log-to-hand-instead", card = s.name_arg(id)));
            *dest = ((Zone::Hand(owner), false, None), None, vec![]);
        }
        // Rule 701.20a: revealed to every player where it is, as the
        // replacement applies (the new object it becomes is known to them,
        // 400.7: whoever saw it before it moved).
        Instead::Reveal(inner) => {
            s.log(msg!("log-revealed-instead", card = s.name_arg(id)));
            crate::visibility::show(s, &[id], None, crate::visibility::RevealEnds::Effect);
            apply_graveyard_instead(s, id, owner, dest, follows, (*inner, src, controller));
        }
        Instead::Then(inner, then) => {
            follows.push((then, src, controller));
            apply_graveyard_instead(s, id, owner, dest, follows, (*inner, src, controller));
        }
        // An optional one applies here only once chosen (its inner
        // replacement is what `graveyard_replacements` lists).
        _ => {}
    }
}
