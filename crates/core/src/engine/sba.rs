//! State-based actions (rule 704) and ending the game (rule 104).
//!
//! Rules implemented here:
//! - 704.1-704.4: state-based actions happen automatically, without the
//!   stack (405.6f), whenever a player would receive priority (704.3,
//!   `priority::give_priority`), repeated until none apply, and never in the
//!   middle of a resolving spell (704.4); 704.2: no player controls them;
//!   704.1a: abilities that watch for a game state are triggered abilities
//!   (`triggers`), not state-based actions.
//! - 704.5 (704.5a-d, 704.5f-k, 704.5m-n, 704.5q-r, 704.5z): the actions
//!   themselves (704.5z / 303.7a: a player keeps only their newest Role on
//!   a permanent);
//!   704.8: an object leaving the battlefield this way uses information from
//!   before any of the simultaneous actions (everything is collected before
//!   anything moves).
//! - 104.1, 104.2 / 104.2a-b, 104.3 / 104.3a-e, 104.4, 104.4a: winning, losing and drawing;
//!   111.7 / 704.5d: tokens off the battlefield cease to exist; 122.4 /
//!   704.5r: "can't have more than N counters"; 122.3 /
//!   704.5q: +1/+1 and -1/-1 counters annihilate; 704.5s: a Saga is
//!   sacrificed after its final chapter (`mechanics::saga`); 704.5v /
//!   704.5w: a battle with 0 defense, 704.5x: a battle's protector, and
//!   310.10: a battle attached to something (`mechanics::battle`); 704.5aa: a
//!   player with start your engines! gets speed 1 (`mechanics::speed`); 120.5: damage doesn't
//!   destroy a creature by itself, the state-based action does (704.5g).
use crate::ability::{ProposedEvent, StaticAbility};
use crate::action::GameAction;
use crate::card::CardType;
use crate::engine::ask::{Shown, ask, option_of, trial};
use crate::engine::asker::Asker;
use crate::engine::{targets, zones};
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::object::{CounterKind, GameObject};
use crate::player::PlayerStatus;
use crate::state::{Decision, GameState, GameStatus};
use crate::zone::Zone;

/// Everything one check found (rule 704.3): the actions are collected from
/// the same game state, then performed together.
#[derive(Default)]
struct Check {
    losers: Vec<PlayerId>,
    tokens_gone: Vec<ObjectId>,
    to_graveyard: Vec<ObjectId>,
    to_destroy: Vec<ObjectId>,
    auras_to_graveyard: Vec<ObjectId>,
    unattach: Vec<ObjectId>,
    annihilate: Vec<(ObjectId, u32)>,
    /// Rules 122.4 / 704.5r: counters beyond "can't have more than N".
    too_many: Vec<(ObjectId, CounterKind, u32)>,
    /// Permanents their controllers sacrifice (704.5s: a Saga after its
    /// final chapter).
    sacrifice: Vec<ObjectId>,
    /// Rule 704.5aa: players whose speed becomes 1.
    speeds_start: Vec<PlayerId>,
    /// Rules 704.5x / 310.11: battles that get a new protector.
    new_protectors: Vec<(ObjectId, PlayerId)>,
}

impl Check {
    /// Whether anything but destruction applies (destroying an
    /// indestructible creature does nothing, so it doesn't count).
    fn is_empty_but_destroy(&self) -> bool {
        self.losers.is_empty()
            && self.tokens_gone.is_empty()
            && self.to_graveyard.is_empty()
            && self.auras_to_graveyard.is_empty()
            && self.unattach.is_empty()
            && self.annihilate.is_empty()
            && self.too_many.is_empty()
            && self.sacrifice.is_empty()
            && self.speeds_start.is_empty()
            && self.new_protectors.is_empty()
    }
}

/// Rule 704.5g: whether lethal damage is marked on `creature`; for one that
/// only lethal damage from a single source destroys, whether one source dealt
/// that much of it.
fn lethally_damaged(s: &GameState, creature: &GameObject) -> bool {
    let lethal = |marked| crate::engine::damage::lethal_damage_left(s, creature.id, marked) == 0;
    lethal(creature.damage)
        && (!s.restricted(creature.id, |r| {
            matches!(
                r,
                crate::ability::Restriction::LethalDamageOnlyFromOneSource
            )
        }) || creature.damage_by_source.values().any(|n| lethal(*n)))
}

/// Rule 704.5: which state-based actions apply right now.
fn check(s: &GameState) -> Check {
    let mut c = Check::default();

    // Rules 704.5a-c: 0 or less life, a draw from an empty library since
    // the last check, ten or more poison counters.
    for id in s.players_in_game() {
        // Rule 101.1: a "you can't lose the game" static ability overrides
        // these. Rule 104.3d: ten or more poison counters.
        let p = s.player(id);
        // Rule 704.5a, unless "you don't lose the game for having 0 or less
        // life" (101.1).
        let zero_life =
            p.life <= 0 && !s.player_has(id, |st| matches!(st, StaticAbility::NoLossForZeroLife));
        if !cant_lose(s, id) && (zero_life || p.drew_from_empty_library || p.poison() >= 10) {
            c.losers.push(id);
        }
    }

    // Rule 704.5d: tokens that aren't on the battlefield cease to exist;
    // 702.26d: a phased-out token is still on the battlefield.
    c.tokens_gone = s
        .objects
        .values()
        .filter(|o| o.card.is_token && !matches!(o.zone, Zone::Battlefield | Zone::PhasedOut))
        .map(|o| o.id)
        .collect();

    // Rules 704.5f-i: creatures and planeswalkers.
    for obj in s.permanents() {
        let Some(chars) = s.characteristics_arc(obj.id) else {
            continue;
        };
        // Rules 306.9 / 704.5i: a planeswalker with 0 loyalty, one that's also
        // a creature too.
        let no_loyalty = chars.has_type(CardType::Planeswalker)
            && obj.counter(&CounterKind::Loyalty) == 0
            && !s.zero_loyalty_exempt(obj.id);
        if chars.is_creature() {
            let toughness = s.toughness(obj.id).unwrap_or(0);
            // Rule 302.4b: toughness is the damage needed to destroy it
            // (or power, where lethal damage is judged by it: then at least
            // 1 damage, 120.6). Rule 704.7: a creature with 0 toughness and
            // lethal damage is put into the graveyard once, by 704.5f (so
            // it can't be regenerated), not also destroyed.
            if toughness <= 0 || no_loyalty {
                c.to_graveyard.push(obj.id);
            } else if lethally_damaged(s, obj) || obj.deathtouch_damage {
                c.to_destroy.push(obj.id);
            }
        } else if no_loyalty {
            c.to_graveyard.push(obj.id);
        }
    }

    // Rules 704.5v / 704.5w / 310.7 / 310.8: a battle with 0 defense (a
    // Siege unless its ability has triggered and not left the stack).
    c.to_graveyard
        .extend(crate::mechanics::battle::to_graveyard(s));
    // Rules 704.5x / 704.5y / 310.11 / 310.12a: a battle with no protector, or one
    // who can't be, gets a new one or goes to its owner's graveyard.
    for repair in crate::mechanics::battle::protector_repairs(s) {
        match repair {
            crate::mechanics::battle::ProtectorRepair::NewProtector(id, p) => {
                c.new_protectors.push((id, p))
            }
            crate::mechanics::battle::ProtectorRepair::ToGraveyard(id) => {
                if !c.to_graveyard.contains(&id) {
                    c.to_graveyard.push(id);
                }
            }
        }
    }
    // Rule 310.10: a battle attached to a permanent becomes unattached.
    for obj in s.permanents() {
        if obj.attached_to.is_some()
            && s.characteristics_arc(obj.id)
                .is_some_and(|c| c.has_type(CardType::Battle))
        {
            c.unattach.push(obj.id);
        }
    }

    // Rule 704.5m: an Aura not attached, or attached to something it can't
    // enchant (303.4c-d), goes to its owner's graveyard. Rule 704.5n: an
    // Equipment attached to an illegal permanent (301.5c) becomes
    // unattached.
    for obj in s.permanents() {
        if targets::enchant_filter_of(s, obj.id).is_some() {
            // Rule 702.16c: not to a permanent with protection from it.
            // Rule 303.4d: an Aura can't enchant itself, and one that's
            // also a creature can't enchant anything.
            let legal = !s.is_creature(obj.id)
                && obj.attached_to.is_some_and(|t| {
                    t != obj.id
                    && s.object(t).is_some_and(|o| {
                        // Rule 303.4a: "enchant creature card in a
                        // graveyard" (its filter says so). Protection
                        // functions only on the battlefield (113.6).
                        matches!(o.zone, crate::zone::Zone::Graveyard(_))
                            || o.is_on_battlefield()
                            // Rules 702.16n / 702.16p: unless the protection
                            // doesn't remove it.
                            && !targets::protection_removes(s, t, obj.id)
                    })
                    // Rule 303.4c: its enchant ability and other effects.
                    && targets::can_enchant(s, obj.id, t, obj.controller)
                });
            if !legal {
                if obj.bestowed {
                    // Rules 702.103f-g: an exception to 704.5m: a bestowed
                    // Aura becomes unattached and ceases to be bestowed.
                    c.unattach.push(obj.id);
                } else {
                    c.auras_to_graveyard.push(obj.id);
                }
            }
        } else if let Some(filter) = obj.card.enchant_player() {
            // Rule 702.5d: an Aura that enchants players must be attached to
            // a player (still in the game) it can enchant.
            let legal = obj.attached_to.is_none()
                && obj.attached_to_player.is_some_and(|p| {
                    s.player(p).in_game()
                        && match filter {
                            crate::target::ControllerFilter::You => p == obj.controller,
                            crate::target::ControllerFilter::Opponent => p != obj.controller,
                            _ => true,
                        }
                        // Rule 702.16c: not to a player with protection
                        // from it.
                        && !targets::player_protected_from(s, p, obj.id)
                });
            if !legal {
                c.auras_to_graveyard.push(obj.id);
            }
        } else if obj.attached_to_player.is_some() {
            // Rule 704.5p: a permanent that's no longer an Aura becomes
            // unattached from the player.
            c.unattach.push(obj.id);
        } else if crate::mechanics::fortify::is_fortification(s, obj.id)
            && let Some(t) = obj.attached_to
        {
            // Rules 301.6 / 704.5n: a Fortification attached to anything
            // but a land (or that's a creature) becomes unattached, and
            // (702.16d) one on a permanent with protection from it.
            if !crate::mechanics::fortify::can_fortify(s, obj.id, t)
                || targets::protected_from(s, t, Some(obj.id))
            {
                c.unattach.push(obj.id);
            }
        } else if (obj.card.is_equipment()
            // Rule 704.5n: an Equipment as it is now, printed or made one
            // by an effect.
            || s.characteristics_arc(obj.id).is_some_and(|c| c.is_equipment()))
            && let Some(t) = obj.attached_to
            && (t == obj.id
                || !s.is_creature(t)
                // Rule 301.5c: an Equipment that's also a creature or that
                // lost the subtype can't equip. Reconfigure (702.151) only
                // lets a creature become attached: attached, it stops being
                // a creature (702.151b), and one that's somehow still a
                // creature becomes unattached.
                || s.is_creature(obj.id)
                || s.characteristics_arc(obj.id).is_none_or(|c| !c.is_equipment())
                // Rule 301.5c: "can be attached only to [filter]".
                || !s.attach_only_to_allows(obj.id, t)
                // Rule 702.16d: nor one with protection from the Equipment,
                // unless that doesn't remove it (702.16p).
                || targets::protection_removes(s, t, obj.id))
        {
            c.unattach.push(obj.id);
        } else if obj.attached_to.is_some()
            && !obj.card.is_equipment()
            && s.characteristics_arc(obj.id).is_some_and(|c| {
                !c.is_equipment()
                    && !c
                        .subtypes
                        .iter()
                        .any(|t| t == "Aura" || t == "Fortification")
            })
        {
            // Rule 704.5p: a permanent that's neither an Aura, an
            // Equipment nor a Fortification (an artifact an effect made an
            // Equipment, now a creature or no longer one) becomes
            // unattached and stays on the battlefield.
            c.unattach.push(obj.id);
        }
    }

    // Rules 704.5z / 303.7a: of the Roles one player controls attached to
    // the same permanent, all but the one with the most recent timestamp
    // go to their owners' graveyards (Roles other players control stay).
    for id in crate::mechanics::role::redundant_roles(s) {
        if !c.auras_to_graveyard.contains(&id) {
            c.to_graveyard.push(id);
        }
    }

    // Rules 704.5k / 205.4f: the world rule. Of two or more world
    // permanents, all but the one that has been a world permanent for the
    // shortest time (the newest timestamp) go to their owners' graveyards;
    // with a tie for newest, all of them do.
    let worlds: Vec<(ObjectId, u64)> = s
        .permanents()
        .filter(|o| {
            s.characteristics_arc(o.id)
                .is_some_and(|c| c.supertypes.contains(&crate::card::Supertype::World))
        })
        .map(|o| (o.id, o.timestamp))
        .collect();
    if worlds.len() >= 2 {
        let newest = worlds.iter().map(|(_, t)| *t).max().unwrap_or(0);
        let tied = worlds.iter().filter(|(_, t)| *t == newest).count() > 1;
        c.to_graveyard.extend(
            worlds
                .iter()
                .filter(|(_, t)| tied || *t != newest)
                .map(|(id, _)| *id),
        );
    }

    // Rule 704.5q: +1/+1 and -1/-1 counters on the same permanent
    // annihilate, N of each.
    for obj in s.permanents() {
        let plus = obj.counter(&CounterKind::PlusOnePlusOne);
        let minus = obj.counter(&CounterKind::MinusOneMinusOne);
        // Any that can't be removed stay, and the others go (101.2).
        if plus > 0
            && minus > 0
            && !(s.cant_lose_counters(obj.id, &CounterKind::PlusOnePlusOne)
                && s.cant_lose_counters(obj.id, &CounterKind::MinusOneMinusOne))
        {
            c.annihilate.push((obj.id, plus.min(minus)));
        }
    }

    // Rules 704.5r / 122.4: a permanent that can't have more than N
    // counters of a kind loses all but N of them.
    for obj in s.permanents() {
        for st in s.active_statics(obj).iter() {
            if let StaticAbility::MaxCounters { counter, max } = st
                && obj.counter(counter) > *max
                && !s.cant_lose_counters(obj.id, counter)
            {
                c.too_many.push((obj.id, counter.clone(), *max));
            }
        }
    }

    // Rules 704.5s / 715.4: a Saga past its final chapter.
    c.sacrifice = crate::mechanics::state_based_sacrifices(s);

    // Rule 704.5aa: a player who controls a permanent with start your
    // engines! and has no speed.
    c.speeds_start = crate::mechanics::speed::starting_speeds(s);
    c
}

/// Performs state-based actions until none apply (rule 704.3). Returns
/// whether anything happened.
///
/// Rule 704.2: nothing here asks a player whether to perform an action;
/// the choices are the rules' own: which legend to keep (704.5j), and which
/// of two things done at once to a permanent happens (`dying_first`).
pub(crate) fn run(s: &mut GameState) -> bool {
    // What the legend rule's choices put into their owners' graveyards with
    // everything else the check does (704.3).
    let mut legends: Vec<ObjectId> = vec![];
    // Rule 704.5u: and the sectors chosen.
    let mut sectors = vec![];
    // Rule 611.2b: "for as long as" durations that have lapsed are over
    // before anything is checked.
    zones::end_lapsed_durations(s);
    // Rule 613.1b: and control is as the effects that apply now say.
    crate::engine::control::settle(s);
    let mut any = false;
    loop {
        // Rule 704.3: every applicable action is found first, then all are
        // performed as one event.
        targets::record_already_attached(s);
        crate::mechanics::sector::lapse(s);
        if let Some(decision) = s.with_layers(|| crate::mechanics::sector::next_choice(s, &sectors))
            && let Decision::ChooseSector { object, .. } = decision
        {
            let Some(sector) = ask(s, decision, Shown::Now, |_, answer| {
                option_of(&crate::mechanics::sector::Sector::ALL, answer)
            }) else {
                return true;
            };
            sectors.push((object, sector));
            continue;
        }
        // One layer session for the whole (read-only) check.
        let (found, legend_rule) = s.with_layers(|| {
            let ask = legend_rule_decision(s, &legends);
            (check(s), ask)
        });
        // Rule 704.5j: the one that needs a choice, made before all of them
        // are performed together.
        if let Some(decision) = legend_rule {
            let Decision::LegendRule { candidates, .. } = decision.clone() else {
                unreachable!("what legend_rule_decision asks");
            };
            let Some(leave) = ask(s, decision, Shown::Now, |_, answer| {
                legends_leaving(candidates, answer)
            }) else {
                return true;
            };
            legends.extend(leave);
            continue;
        }
        let Some(dying) = dying_first(s, &found) else {
            return true;
        };
        crate::engine::history::new_group(s);
        // Rules 704.5b / 704.5h: a draw from an empty library and damage
        // from a deathtouch source count "since the last time state-based
        // actions were checked": this check has seen them, so a later one
        // doesn't (a player who couldn't lose then, or an indestructible
        // creature, isn't caught by it once that's over).
        for id in s.players_in_game().collect::<Vec<_>>() {
            s.player_mut(id).drew_from_empty_library = false;
        }
        let marked: Vec<ObjectId> = s
            .objects
            .values()
            .filter(|o| o.deathtouch_damage)
            .map(|o| o.id)
            .collect();
        for id in marked {
            if let Some(o) = s.object_mut(id) {
                o.deathtouch_damage = false;
            }
        }
        let legends = std::mem::take(&mut legends);
        let sectors = std::mem::take(&mut sectors);
        let mut changed =
            !found.is_empty_but_destroy() || !legends.is_empty() || !sectors.is_empty();
        crate::mechanics::sector::assign(s, sectors);

        let died = dying_apart(s, &dying, &found.to_destroy);
        for id in found.losers {
            // Rule 614.1a: "if you would lose the game, instead ...".
            if loss_replaced(s, id) {
                changed = true;
                continue;
            }
            player_lost(s, id);
            s.log(msg!("log-loses-game", player = s.player_arg(id)));
        }
        for card in died {
            s.player_mut(card.owner).graveyard.push(card.id);
            s.objects.insert(card.id, card);
        }
        for id in found.speeds_start {
            s.player_mut(id).speed = Some(1);
            s.log(msg!("log-speed", player = s.player_arg(id), speed = 1));
        }
        for id in found.tokens_gone {
            zones::remove_object(s, id);
        }
        for (id, p) in found.new_protectors {
            if let Some(o) = s.object_mut(id) {
                o.protector = Some(p);
                // Rule 506.4: it's removed from combat.
                crate::engine::combat::remove_from_combat(s, id);
            }
            s.log(msg!(
                "log-now-protects",
                player = s.player_arg(p),
                card = s.name_arg(id)
            ));
        }
        for id in found.to_graveyard {
            put_into_graveyard(s, id, false);
        }
        for id in legends {
            if let Some(owner) = s.object(id).map(|o| o.owner) {
                s.log(msg!("log-legend-rule", card = s.name_arg(id)));
                zones::move_object(s, id, Zone::Graveyard(owner));
            }
        }
        for id in found.auras_to_graveyard {
            put_into_graveyard(s, id, true);
        }
        for id in zones::regenerating_last(s, found.to_destroy) {
            // Rule 704.3: also when something else happened instead (614.6:
            // umbra armor, a regeneration shield), which may leave more to
            // do; to an indestructible creature nothing did (702.12b).
            let indestructible = zones::indestructible_as_destroyed(s, id);
            zones::destroy(s, id);
            changed |= !indestructible;
        }
        for id in found.unattach {
            zones::unattach(s, id);
        }
        for id in found.sacrifice {
            s.log(msg!("log-sacrificed-sba", card = s.name_arg(id)));
            zones::sacrifice(s, id);
        }
        // Rules 704.5q / 704.5r: the excess counters are removed (122.1), so
        // "whenever a counter is removed" sees them.
        for (id, counter, max) in found.too_many {
            let have = s.object(id).map_or(0, |o| o.counter(&counter));
            if have > max {
                crate::engine::resolve::remove_counters(s, id, &counter, have - max, None);
            }
        }
        for (id, k) in found.annihilate {
            crate::engine::resolve::remove_counters(s, id, &CounterKind::PlusOnePlusOne, k, None);
            crate::engine::resolve::remove_counters(s, id, &CounterKind::MinusOneMinusOne, k, None);
        }

        // Rules 704.5t / 309.6: a dungeon whose venture marker is on its
        // bottommost room is completed.
        if crate::mechanics::dungeon::state_based_action(s) {
            changed = true;
        }

        check_game_end(s);
        if s.is_finished() {
            return true;
        }

        if !changed {
            break;
        }
        any = true;
    }
    any
}

/// Rule 704.3: state-based actions are performed as one event, and what
/// happens instead of a player losing the game may move a permanent that
/// another of them puts into a graveyard ("instead shuffle all permanents
/// you own into your library", as a creature of theirs dies): only one of
/// the two happens to it, and its controller chooses which. Those chosen to
/// go to the graveyard; `None` while that's still to be answered.
fn dying_first(s: &mut GameState, found: &Check) -> Option<Vec<ObjectId>> {
    use crate::state::{ChosenFor, EffectChoice, Wanted};
    use crate::target::ObjectFilter;
    let leaving = || found.to_graveyard.iter().chain(&found.to_destroy).copied();
    let replaces_losing = |st: &StaticAbility| {
        matches!(
            st,
            StaticAbility::Replace {
                event: ProposedEvent::LoseGame { .. },
                ..
            }
        )
    };
    if found.losers.is_empty()
        || leaving().next().is_none()
        || !crate::engine::replacement::could_apply(s, None, &replaces_losing)
    {
        return Some(vec![]);
    }
    let mut moved = trial(s);
    for player in &found.losers {
        loss_replaced(&mut moved, *player);
    }
    let mut died = trial(s);
    for id in &found.to_graveyard {
        put_into_graveyard(&mut died, *id, false);
    }
    for id in &found.to_destroy {
        zones::destroy(&mut died, *id);
    }
    let gone = |s: &GameState, id| !s.object(id).is_some_and(|o| o.is_on_battlefield());
    let torn: Vec<ObjectId> = leaving()
        .filter(|id| gone(&moved, *id) && gone(&died, *id))
        .collect();
    let mut chosen = vec![];
    // Rule 101.4: in turn order.
    for player in s.apnap_order() {
        let theirs: Vec<ObjectId> = torn
            .iter()
            .copied()
            .filter(|id| s.object(*id).is_some_and(|o| o.controller == player))
            .collect();
        if theirs.is_empty() {
            continue;
        }
        let creatures = theirs.iter().all(|id| s.is_creature(*id));
        let filter = if creatures {
            ObjectFilter::creature()
        } else {
            ObjectFilter::permanent()
        };
        let choice = EffectChoice::ChooseObjects {
            candidates: theirs.clone(),
            count: theirs.len(),
            per_type: false,
            up_to: true,
            together: vec![],
            add_to_chosen: false,
            counter: None,
            counter_removed: false,
            chosen_for: ChosenFor::Graveyard,
            wanted: Some(Wanted {
                filter,
                you: player,
                any_number: true,
            }),
        };
        let question = Decision::EffectChoice { player, choice };
        let answer = ask(s, question, Shown::Now, |_, answer| {
            let GameAction::ChooseObjects { objects, .. } = answer else {
                return Err(InvalidAction::NoDecisionPending);
            };
            let mut seen = objects.clone();
            seen.sort();
            seen.dedup();
            if seen.len() < objects.len() || !objects.iter().all(|id| theirs.contains(id)) {
                return Err(InvalidAction::InvalidChoice {
                    reason: msg!("errors-choose-any-candidates"),
                });
            }
            Ok(objects.clone())
        });
        chosen.extend(answer?);
    }
    Some(chosen)
}

/// Puts `dying` (those of them in `destroyed` are destroyed) into their
/// owners' graveyards, and takes the cards out of there until what happens
/// instead of a player losing the game at the same time is done, which sees
/// the graveyards as they were.
fn dying_apart(
    s: &mut GameState,
    dying: &[ObjectId],
    destroyed: &[ObjectId],
) -> Vec<crate::shared::Shared<GameObject>> {
    let mut died = vec![];
    for id in dying {
        let Some(owner) = s.object(*id).map(|o| o.owner) else {
            continue;
        };
        let before = s.player(owner).graveyard.clone();
        if destroyed.contains(id) {
            zones::destroy(s, *id);
        } else {
            put_into_graveyard(s, *id, false);
        }
        let mut arrived = s.player(owner).graveyard.clone();
        arrived.retain(|card| !before.contains(card));
        let there = &mut s.player_mut(owner).graveyard;
        there.retain(|card| !arrived.contains(card));
        died.extend(arrived.iter().filter_map(|card| s.objects.remove(card)));
    }
    died
}

fn put_into_graveyard(s: &mut GameState, id: ObjectId, not_legally_attached: bool) {
    let Some(owner) = s.object(id).map(|o| o.owner) else {
        return;
    };
    s.log(if not_legally_attached {
        msg!("log-put-into-graveyard-unattached", card = s.name_arg(id))
    } else {
        msg!("log-put-into-graveyard", card = s.name_arg(id))
    });
    zones::move_object(s, id, Zone::Graveyard(owner));
}

/// Rule 704.5j, judged on current characteristics: legendary permanents
/// that have the same name (rule 201.2a; a name changed by an effect
/// counts, and nameless objects share no name), and that aren't among
/// `leaving`, put into a graveyard by the choices already made. Rule 101.4:
/// the active player chooses first.
fn legend_rule_decision(s: &GameState, leaving: &[ObjectId]) -> Option<Decision> {
    for player in s.apnap_order() {
        let legends: Vec<(ObjectId, std::sync::Arc<crate::card::CardDefinition>)> = s
            .permanents()
            .filter(|o| o.controller == player && !leaving.contains(&o.id))
            .filter_map(|o| s.characteristics_arc(o.id).map(|c| (o.id, c)))
            .filter(|(_, c)| c.is_legendary())
            .collect();
        // Rule 704.5j: "the legend rule doesn't apply to [filter]": a
        // static ability exempts the permanents it names.
        let legends = if legends.len() >= 2 {
            let exempt = legend_rule_exemptions(s);
            legends
                .into_iter()
                .filter(|(id, _)| {
                    !exempt.iter().any(|(filter, controller, source)| {
                        crate::engine::targets::object_matches(
                            s,
                            filter,
                            *id,
                            Asker::new(*controller, Some(*source)),
                        )
                    })
                })
                .collect()
        } else {
            legends
        };
        for (_, legend) in &legends {
            let candidates: Vec<ObjectId> = legends
                .iter()
                .filter(|(_, c)| c.shares_name_with(legend))
                .map(|(id, _)| *id)
                .collect();
            if candidates.len() >= 2 {
                return Some(Decision::LegendRule {
                    player,
                    name: legend.name.clone(),
                    candidates,
                    leaving: leaving.to_vec(),
                });
            }
        }
    }
    None
}

/// The static abilities saying "the legend rule doesn't apply to
/// [filter]" (rule 704.5j), each with its controller and source.
fn legend_rule_exemptions(s: &GameState) -> Vec<(crate::target::ObjectFilter, PlayerId, ObjectId)> {
    let _layers = s.layer_session();
    s.static_sources()
        .flat_map(|src| {
            s.active_statics(src)
                .into_iter()
                .filter_map(|st| match st {
                    crate::ability::StaticAbility::LegendRuleDoesntApply { filter } => {
                        Some((filter, src.controller, src.id))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Rule 704.5j: of `candidates`, those the answer to a
/// `Decision::LegendRule` doesn't keep.
fn legends_leaving(
    candidates: Vec<ObjectId>,
    answer: &GameAction,
) -> Result<Vec<ObjectId>, InvalidAction> {
    match answer {
        GameAction::ChooseObjects { objects, .. } if matches!(objects.as_slice(), [kept] if candidates.contains(kept)) =>
        {
            let mut leaving = candidates;
            leaving.retain(|id| *id != objects[0]);
            Ok(leaving)
        }
        _ => Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-choose-exactly-one-candidate"),
        }),
    }
}

/// Rule 101.1: whether "[player] can't lose the game" beats the rules that
/// would end the game for them.
fn cant_lose(s: &GameState, player: PlayerId) -> bool {
    s.player_cant(player, |event| match event {
        ProposedEvent::LoseGame { who } => Some(*who),
        _ => None,
    })
}

/// Rule 104.3: `player` loses the game and leaves it; "whenever a player
/// loses the game" sees it (`GameEvent::PlayerLost`, 603.2).
pub(crate) fn player_lost(s: &mut GameState, player: PlayerId) {
    s.player_mut(player).status = PlayerStatus::Lost;
    crate::engine::triggers::fire(s, crate::event::GameEvent::PlayerLost { player });
}

/// Rule 104.3e: an effect states that `player` loses the game; they leave
/// it at once (unless they can't lose, rule 101.1). Returns whether they
/// lost.
pub(crate) fn lose_game(s: &mut GameState, player: PlayerId) -> bool {
    if !s.player(player).in_game() || cant_lose(s, player) {
        return false;
    }
    // Rule 614.1a: "if you would lose the game, instead ...".
    if loss_replaced(s, player) {
        return false;
    }
    player_lost(s, player);
    s.log(msg!("log-loses-game", player = s.player_arg(player)));
    check_game_end(s);
    true
}

/// Rules 614.1a / 104.3: `player` would lose the game (by a state-based
/// action, 704.5a-c, or an effect, 104.3e): a replacement effect
/// ("if you would lose the game, instead ...", `ProposedEvent::LoseGame`)
/// may replace that; then they don't lose, and its effect happens for its
/// controller, "that player" being the one who would have lost. One such
/// effect applies (614.5: the event is gone after it). Returns whether the
/// loss was replaced.
fn loss_replaced(s: &mut GameState, player: PlayerId) -> bool {
    use crate::ability::{Instead, ProposedEvent};
    use crate::engine::replacement::{self, Applicable};
    let mut loses = true;
    replacement::apply_all(
        s,
        &mut loses,
        player,
        crate::target::Target::Player(player),
        |s, _| msg!("replacement-event-lose-game", player = s.player_arg(player)),
        |s, loses| {
            if !*loses {
                return vec![];
            }
            replacement::static_replacements(s, None, |e| {
                matches!(e, ProposedEvent::LoseGame { .. })
            })
            .into_iter()
            .filter_map(|(src, index, st)| match st {
                StaticAbility::Replace {
                    event: ProposedEvent::LoseGame { who },
                    instead,
                } if GameState::who_ok(who, player, src.controller) => {
                    // "The next time": used up once applied (611.2a).
                    let (instead, once) = match instead {
                        Instead::NextTimeOnly(inner) => (*inner, true),
                        other => (other, false),
                    };
                    let Instead::Effect(effect) = instead else {
                        return None;
                    };
                    Some(
                        Applicable::of_static(src, index, (effect, src.controller, src.id, once))
                            .with_side_effects(true),
                    )
                }
                _ => None,
            })
            .collect()
        },
        |s, loses, (effect, controller, source, once)| {
            s.log(msg!("log-loss-replaced", player = s.player_arg(player)));
            *loses = false;
            if once {
                crate::engine::zones::end_granted_player_abilities(s, source);
            }
            let mut ctx = crate::state::ResolutionContext::new(controller, source);
            ctx.that_player = Some(player);
            crate::engine::resolve::execute(s, &effect, &ctx);
        },
    );
    !loses
}

/// Rule 104.4c: an effect states that the game is a draw; it ends at once
/// (104.1) with no winner.
pub(crate) fn draw_game(s: &mut GameState) {
    if s.is_finished() {
        return;
    }
    s.status = GameStatus::Finished { winner: None };
    s.priority = None;
    s.pending = None;
    s.log(msg!("log-effect-draw"));
}

/// Rule 104.2b: an effect states that `player` wins the game, which (with
/// the game ending at once, 104.1) means each opponent loses it; an
/// opponent's "your opponents can't win the game" stops that.
pub(crate) fn win_game(s: &mut GameState, player: PlayerId) {
    if !s.player(player).in_game() {
        return;
    }
    // Rule 101.1: "[they] can't win the game" beats it.
    if s.player_cant(player, |event| match event {
        ProposedEvent::WinGame { who } => Some(*who),
        _ => None,
    }) {
        return;
    }
    let opponents: Vec<PlayerId> = s
        .opponents(player)
        .into_iter()
        .filter(|o| s.player(*o).in_game())
        .collect();
    s.log(msg!("log-effect-wins", player = s.player_arg(player)));
    // Rule 104.2b: the effect makes them win, whatever lets an opponent
    // not lose ("you can't lose the game" alone: Lich's Mastery's
    // ruling): each opponent leaves the game.
    for opponent in opponents {
        player_lost(s, opponent);
        s.log(msg!("log-loses-game", player = s.player_arg(opponent)));
    }
    check_game_end(s);
}

/// Rules 104.1 / 104.2a: the last player standing wins; 104.4 / 104.4a:
/// nobody left is a draw.
pub(crate) fn check_game_end(s: &mut GameState) {
    if s.is_finished() {
        return;
    }
    let remaining: Vec<PlayerId> = s.players_in_game().collect();
    match remaining.as_slice() {
        [winner] => {
            let winner = *winner;
            s.player_mut(winner).status = PlayerStatus::Won;
            s.status = GameStatus::Finished {
                winner: Some(winner),
            };
            s.priority = None;
            s.pending = None;
            s.log(msg!("log-wins-game", player = s.player_arg(winner)));
        }
        [] => {
            s.status = GameStatus::Finished { winner: None };
            s.priority = None;
            s.pending = None;
            s.log(msg!("log-game-draw"));
        }
        _ => {}
    }
}
