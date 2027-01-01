//! Shuffling a library, drawing from it, and cards named for it (rules 121, 701.24).

use super::{
    end_granted_player_abilities, holder_of_player_abilities, move_object, order_arrivals,
};
use crate::ability::{EnterChoiceKind, Instead, ProposedEvent, StaticAbility};
use crate::card::CardDefinition;
use crate::engine::ask::{Shown, ask, stopped, yes_or_no};
use crate::engine::replacement::{Applicable, EffectId};
use crate::engine::{replacement, triggers};
use crate::error::InvalidAction;
use crate::event::GameEvent;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::{ArrivalPlace, Decision, GameState};
use crate::target::Target;
use crate::zone::Zone;

/// Rule 701.24a: shuffles `player`'s library, as the spell or ability
/// resolving now instructs (`GameEvent::Shuffled::cause`).
pub(crate) fn shuffle_library(s: &mut GameState, player: PlayerId) {
    let cause = s.resolving_controller();
    shuffle_library_because(s, player, cause);
}

/// `shuffle_library`, caused by a spell or ability `cause` controls.
pub(super) fn shuffle_library_because(
    s: &mut GameState,
    player: PlayerId,
    cause: Option<PlayerId>,
) {
    // Rule 701.24a: nobody orders the cards put there just before.
    s.arrivals
        .retain(|a| a.owner != player || a.place == ArrivalPlace::Graveyard);
    let revealed_top = s
        .top_card_revealed(player)
        .then(|| s.player(player).library.first().copied())
        .flatten();
    let mut library = std::mem::take(&mut s.player_mut(player).library);
    // Cards just put there came in the order they were gone through.
    let put_there = |e: &GameEvent| matches!(e, GameEvent::ZoneChange { to: Zone::Library(p), .. } if *p == player);
    if s.history.this_turn.unnoted().iter().any(put_there) {
        s.rng.shuffle(&mut library);
    } else {
        s.rng.shuffle_ordered(&mut library);
    }
    s.player_mut(player).library = library;
    // Rule 701.20d: shuffled cards stop being revealed.
    crate::visibility::library_shuffled(s, player);
    // Rules 401.6 / 701.20d: the revealed top card stopped being revealed
    // while the library was shuffled; if it's on top (revealed) again, it's
    // a new object.
    if revealed_top.is_some() && s.player(player).library.first().copied() == revealed_top {
        renew_top_of_library(s, player);
    }
    // Rules 701.24e-f: "whenever [a player] shuffles" triggers for every
    // shuffle, whatever the library holds.
    triggers::fire(s, GameEvent::Shuffled { player, cause });
}

/// Rule 401.6: the top card of `player`'s library becomes a new object
/// without changing zones.
fn renew_top_of_library(s: &mut GameState, player: PlayerId) {
    let Some(old_id) = s.player(player).library.first().copied() else {
        return;
    };
    let Some(old) = s.objects.remove(&old_id) else {
        return;
    };
    let new_id = s.new_object(old.card.clone(), old.owner, old.zone);
    if let Some(obj) = s.object_mut(new_id) {
        obj.previous_id = Some(old_id);
    }
    s.player_mut(player).library[0] = new_id;
    s.log(msg!("log-revealed-top-new-object", id = new_id.to_string()));
}

/// Rule 121.2: an instruction for `player` to draw `n` cards, performed one
/// draw at a time, each replaced draw's effect followed before the next
/// (121.6b, 614.11a); 121.2a: replacement effects that refer to the number
/// of cards apply to the whole instruction first. `already`: the effects
/// already applied to it (614.5). Returns the cards drawn.
pub(crate) fn draw_cards(
    s: &mut GameState,
    player: PlayerId,
    n: u32,
    already: &[EffectId],
) -> Vec<ObjectId> {
    if s.is_finished() {
        return vec![];
    }
    match draw_instruction(s, player, n) {
        Ok(n) => draw_each(s, player, n, already),
        Err((effect, ctx)) => {
            crate::engine::resolve::follow_instead(s, effect, ctx);
            vec![]
        }
    }
}

/// Rules 121.2 / 121.6b / 121.7: `n` draws, one at a time.
fn draw_each(s: &mut GameState, player: PlayerId, n: u32, already: &[EffectId]) -> Vec<ObjectId> {
    let mut drawn = vec![];
    for _ in 0..n {
        if s.is_finished() || stopped(s) {
            break;
        }
        drawn.extend(draw_card(s, player, already));
    }
    drawn
}

/// What a draw replacement does, as it applies.
#[derive(Clone)]
enum DrawInstead {
    Win,
    /// "[Effect] instead", or "you may instead [effect]".
    Effect {
        effect: Box<crate::effect::Effect>,
        optional: bool,
    },
    Count(Instead),
}

/// Rule 121.1: `player` draws a card; the replacement effects in `already`
/// have modified the draw before (rule 614.5: they get no second
/// opportunity). Returns the cards drawn (in the hand): none if the draw was
/// replaced by something else (121.6), which is done, couldn't happen
/// (121.2b), or the library was empty (the player will lose when state-based
/// actions are next checked, rule 704.5b); several if it was replaced by
/// several draws.
pub(crate) fn draw_card(
    s: &mut GameState,
    player: PlayerId,
    already: &[EffectId],
) -> Vec<ObjectId> {
    draw_one(s, player, already).0
}

/// "Draw a card and reveal it" (rules 121.6c, 614.11b): `player` draws a
/// card and reveals it. `None`, and nothing revealed, when the draw was
/// replaced, by one or more draws too: no card drawn for it is "it".
pub(crate) fn draw_and_reveal(
    s: &mut GameState,
    player: PlayerId,
    already: &[EffectId],
) -> Option<ObjectId> {
    if s.is_finished() {
        return None;
    }
    let card = match draw_instruction(s, player, 1) {
        Ok(1) => match draw_one(s, player, already) {
            (drawn, false) => drawn.first().copied(),
            (_, true) => None,
        },
        Ok(n) => {
            draw_each(s, player, n, already);
            None
        }
        Err((effect, ctx)) => {
            crate::engine::resolve::follow_instead(s, effect, ctx);
            None
        }
    }?;
    crate::visibility::show(s, &[card], None, crate::visibility::RevealEnds::Effect);
    s.log(msg!("log-revealed", card = s.name_arg(card)));
    Some(card)
}

/// `draw_card`, and whether the draw was replaced (by something else, or by
/// another number of draws).
fn draw_one(s: &mut GameState, player: PlayerId, already: &[EffectId]) -> (Vec<ObjectId>, bool) {
    // Rule 121.2: cards are drawn one at a time, so what a draw's
    // replacement put into a zone was put there before what the next's does.
    order_arrivals(s);
    // Rule 121.2b: a draw a player can't make doesn't happen (and so isn't
    // replaced, and isn't a draw from an empty library).
    if !s.can_draw(player) {
        s.log(msg!("log-cant-draw-more", player = s.player_arg(player)));
        return (vec![], false);
    }
    // Rules 121.6 / 614.11 / 614.1a: "if you would draw a card [while ...],
    // [instead]"; 121.6a / 614.11: such an effect applies even when the
    // library is empty. Each draw of a sequence is replaced on its own,
    // before the next (121.6b, 614.11a); several apply in the order of
    // rule 616.1. "Draw two cards instead" / "that many plus one" (614.1a)
    // makes the draw several draws, each of which the other effects may
    // still replace (614.5: not the ones already applied, 616.1f).
    #[derive(Clone)]
    struct Replaced {
        effect: crate::effect::Effect,
        optional: bool,
        controller: PlayerId,
        source: ObjectId,
        ability: usize,
        x: u32,
        /// "This" and the targets in the effect: for an effect a spell or
        /// ability created, that one's source and targets.
        this: ObjectId,
        targets: Vec<Option<Target>>,
    }
    #[derive(Clone)]
    struct Draw {
        /// Replaced by winning the game.
        won: bool,
        /// Replaced by an effect, followed below: whether it's optional, its
        /// controller, source and X, and the ability's number.
        replaced: Option<Replaced>,
        count: u32,
        applied: Vec<EffectId>,
    }
    // The same outcome whatever order the effects were applied in (an
    // effect instead is never tried out: it has side effects).
    impl PartialEq for Draw {
        fn eq(&self, other: &Self) -> bool {
            let sorted = |d: &Draw| {
                let mut v = d.applied.clone();
                v.sort();
                v
            };
            self.won == other.won
                && self.replaced.is_some() == other.replaced.is_some()
                && self.count == other.count
                && sorted(self) == sorted(other)
        }
    }
    let mut draw = Draw {
        won: false,
        replaced: None,
        count: 1,
        applied: already.to_vec(),
    };
    replacement::apply_all(
        s,
        &mut draw,
        player,
        Target::Player(player),
        |s, _| msg!("replacement-event-draw", player = s.player_arg(player)),
        |s, draw| {
            if draw.won || draw.replaced.is_some() || draw.count != 1 {
                return vec![];
            }
            replacement::static_replacements(s, None, |e| matches!(e, ProposedEvent::Draw { .. }))
                .into_iter()
                .filter(|(src, index, _)| !draw.applied.contains(&EffectId::Static(src.id, *index)))
                .filter_map(|(src, index, st)| {
                    let StaticAbility::Replace {
                        event: ProposedEvent::Draw { who, condition, .. },
                        instead,
                    } = st
                    else {
                        return None;
                    };
                    if !GameState::who_ok(who, player, src.controller)
                        || !condition.as_ref().is_none_or(|c| {
                            crate::engine::resolve::condition_holds(
                                s,
                                c,
                                src.controller,
                                Some(src.id),
                                src.kicked,
                            )
                        })
                    {
                        return None;
                    }
                    // "The next time": used up once applied (611.2a).
                    let (instead, once) = match instead {
                        Instead::NextTimeOnly(inner) => (*inner, true),
                        other => (other, false),
                    };
                    let what = match instead.evaluated(s, src.controller, src.id) {
                        Instead::WinTheGame => DrawInstead::Win,
                        Instead::Effect(effect) => DrawInstead::Effect {
                            effect,
                            optional: false,
                        },
                        Instead::Optional(inner) => match *inner {
                            Instead::Effect(effect) => DrawInstead::Effect {
                                effect,
                                optional: true,
                            },
                            _ => return None,
                        },
                        i @ (Instead::Double | Instead::Plus(_)) => DrawInstead::Count(i),
                        _ => return None,
                    };
                    // Winning or an effect instead happens as it applies.
                    let side_effects = once || !matches!(what, DrawInstead::Count(_));
                    Some(
                        Applicable::of_static(
                            src,
                            index,
                            (what, src.controller, src.id, index, once),
                        )
                        .with_side_effects(side_effects),
                    )
                })
                .collect()
        },
        |s, draw, (what, controller, source, ability, once)| {
            draw.applied.push(EffectId::Static(source, ability));
            s.log(msg!("log-draw-replaced", player = s.player_arg(player)));
            let x = s.object(source).map_or(0, |o| o.x);
            let targets = s.object(source).map_or(vec![], |o| o.kept_targets.clone());
            // Rule 609.7a: the source of an effect a spell or ability
            // created is that spell or that ability's source.
            let this = holder_of_player_abilities(s, source)
                .then(|| s.object(source)?.origin.as_ref().map(|o| o.source))
                .flatten()
                .unwrap_or(source);
            if once {
                // Rules 611.2a / 614.1a: "the next time" has come; the
                // abilities granted with it end.
                end_granted_player_abilities(s, source);
            }
            match what {
                DrawInstead::Win => {
                    draw.won = true;
                    crate::engine::sba::win_game(s, controller)
                }
                DrawInstead::Effect { effect, optional } => {
                    draw.replaced = Some(Replaced {
                        effect: *effect,
                        optional,
                        controller,
                        source,
                        ability,
                        x,
                        this,
                        targets,
                    });
                }
                DrawInstead::Count(Instead::Double) => draw.count *= 2,
                DrawInstead::Count(instead) => {
                    draw.count = (draw.count as i32 + instead.plus_n()).max(0) as u32
                }
            }
        },
    );
    if draw.won {
        return (vec![], true);
    }
    if let Some(replaced) = draw.replaced {
        let Replaced {
            effect,
            optional,
            controller,
            source,
            ability,
            x,
            this,
            targets,
        } = replaced;
        // Rule 614.1a: "you may instead": declined, the draw happens, this
        // effect applied to it (614.5).
        if optional {
            match crate::engine::resolve::apply_optional(s, controller, source, ability) {
                Some(0) => return draw_one(s, player, &draw.applied),
                Some(_) => {}
                None => return (vec![], true),
            }
        }
        // Rule 614.1a: the draw doesn't happen; the effect does, for the
        // replacement's controller, "that player" being the one who would
        // have drawn and X the one its source was given (an activated
        // ability's, for "the next time" effects it created).
        let mut ctx = crate::state::ResolutionContext::new(controller, this);
        ctx.that_player = Some(player);
        ctx.x = x;
        ctx.targets = targets;
        ctx.applied_replacements = draw.applied;
        // Rule 614.1a: the source of the ability causing the draw ("the
        // cycled card"), for what happens instead.
        // Rule 400.7: the card as it is now, if it has moved since (a
        // card discarded to pay a cycling cost is in a graveyard).
        ctx.affected = s.resolving.as_ref().filter(|r| !r.spell).map(|r| {
            s.objects
                .values()
                .find(|o| o.came_from(r.source))
                .map_or(r.source, |o| o.id)
        });
        crate::engine::resolve::follow_instead(s, effect, ctx);
        return (vec![], true);
    }
    if draw.count != 1 {
        return (draw_each(s, player, draw.count, &draw.applied), true);
    }
    if s.player(player).library.is_empty() {
        s.player_mut(player).drew_from_empty_library = true;
        s.log(msg!(
            "log-draws-from-empty-library",
            player = s.player_arg(player)
        ));
        return (vec![], false);
    }
    // Rule 121.1: from the top, unless the player draws from the bottom.
    let from_bottom = s.player_has(player, |st| matches!(st, StaticAbility::DrawFromBottom));
    let library = &mut s.player_mut(player).library;
    let next = if from_bottom { library.len() - 1 } else { 0 };
    let next = library.remove(next);
    let card = move_object(s, next, Zone::Hand(player));
    s.log(msg!("log-draws", player = s.player_arg(player)));
    // Rule 701.20a: "[player] reveals each card they draw".
    if let Some(card) = card
        && s.player_has(player, |st| {
            matches!(st, StaticAbility::RevealEachCardDrawn)
        })
    {
        crate::visibility::show(s, &[card], None, crate::visibility::RevealEnds::Effect);
        s.log(msg!(
            "log-reveals",
            player = s.player_arg(player),
            card = s.name_arg(card)
        ));
    }
    // "Whenever you draw a card" / "your second card each turn" triggers.
    triggers::fire(s, GameEvent::Drew { player, card });
    // Keywords that act as a card is drawn (miracle, 702.94a).
    if let Some(card) = card {
        crate::mechanics::drawn(s, player, card);
    }
    let nth = s.cards_drawn_this_turn(player);
    // Rule 603.11: "reveal the first card you draw each turn" statics
    // reveal it as it's drawn; their linked triggers see it.
    if nth == 1
        && let Some(card) = card
    {
        // Those that say it's revealed, and those that say it may be.
        let revealing = |s: &GameState, ability: &StaticAbility| -> Vec<ObjectId> {
            s.permanents()
                .filter(|o| o.controller == player)
                .filter(|o| s.active_statics(o).iter().any(|st| st == ability))
                .map(|o| o.id)
                .collect()
        };
        let must = revealing(s, &StaticAbility::RevealFirstDrawEachTurn);
        let may = revealing(s, &StaticAbility::MayRevealFirstDrawEachTurn);
        for source in must {
            reveal_drawn(s, player, card, source);
        }
        for source in may {
            // Rule 121.9: they look at it before choosing.
            let question = Decision::RevealDrawn {
                player,
                card,
                source,
            };
            if ask(s, question, Shown::Now, |_, answer| yes_or_no(answer)) == Some(true) {
                reveal_drawn(s, player, card, source);
            }
        }
    }
    (card.into_iter().collect(), false)
}

/// Rules 121.9 / 701.20a: `player` reveals `card` as they draw it, as
/// `source` says; its linked triggers see it (603.11).
fn reveal_drawn(s: &mut GameState, player: PlayerId, card: ObjectId, source: ObjectId) {
    crate::visibility::show(s, &[card], None, crate::visibility::RevealEnds::Effect);
    s.log(msg!(
        "log-reveals-for",
        player = s.player_arg(player),
        card = s.name_arg(card),
        source = s.name_arg(source)
    ));
    triggers::fire(
        s,
        GameEvent::RevealedAsDrawn {
            source,
            player,
            card,
        },
    );
}

/// Rule 121.2a: replacement effects that refer to the number of cards drawn
/// ("if an opponent would draw two or more cards") apply to an instruction to
/// draw `n` cards as a whole. Returns how many draws to make, or the effect
/// replacing the whole instruction, with its context.
fn draw_instruction(
    s: &mut GameState,
    player: PlayerId,
    n: u32,
) -> Result<u32, (crate::effect::Effect, crate::state::ResolutionContext)> {
    // Rule 614.1a: "[draw that many cards plus one / twice that many]
    // instead" changes the number; an effect instead replaces the whole
    // instruction.
    type Replaced = Option<(crate::effect::Effect, PlayerId, ObjectId)>;
    let mut event: (Replaced, u32) = (None, n);
    replacement::apply_all(
        s,
        &mut event,
        player,
        Target::Player(player),
        |s, (_, n)| {
            msg!(
                "replacement-event-draws",
                player = s.player_arg(player),
                count = *n
            )
        },
        |s, (instead, n)| {
            if instead.is_some() {
                return vec![];
            }
            replacement::static_replacements(s, None, |e| {
                matches!(e, ProposedEvent::DrawsSeveral { .. })
            })
            .into_iter()
            .filter_map(|(src, index, st)| match st {
                StaticAbility::Replace {
                    event: ProposedEvent::DrawsSeveral { who, at_least },
                    instead: instead @ (Instead::Effect(_) | Instead::Double | Instead::Plus(_)),
                } if *n >= at_least && GameState::who_ok(who, player, src.controller) => {
                    Some(Applicable::of_static(
                        src,
                        index,
                        (
                            instead.evaluated(s, src.controller, src.id),
                            src.controller,
                            src.id,
                        ),
                    ))
                }
                _ => None,
            })
            .collect()
        },
        |_, (replaced, n), (instead, controller, source)| match instead {
            Instead::Effect(effect) => *replaced = Some((*effect, controller, source)),
            Instead::Double => *n *= 2,
            Instead::Plus(_) => *n = (*n as i32 + instead.plus_n()).max(0) as u32,
            _ => {}
        },
    );
    let (instead, n) = event;
    if let Some((effect, controller, source)) = instead {
        s.log(msg!(
            "log-draws-replaced",
            player = s.player_arg(player),
            count = n
        ));
        // "That player" is the one who would have drawn.
        let mut ctx = crate::state::ResolutionContext::new(controller, source);
        ctx.that_player = Some(player);
        return Err((effect, ctx));
    }
    Ok(n)
}

/// Rule 201.4: the card name a player means by `name` (ignoring case and
/// surrounding spaces): a card's in the game's card table, or else any
/// card's in existence (`registry::card_name`: names aren't definitions,
/// so any card may be named whatever the game holds). A token's name
/// that isn't also a card's isn't one.
fn card_name_meant(s: &GameState, name: &str) -> Option<String> {
    let name = name.trim();
    s.card_table
        .iter()
        .map(|(_, c)| c)
        .filter(|c| !c.is_token)
        .flat_map(|c| c.named_faces().flat_map(|f| f.names()))
        .find(|n| n.eq_ignore_ascii_case(name))
        .map(String::from)
        .or_else(|| crate::registry::card_name(name))
}

/// Rules 201.4 / 201.4a: the card name `name` chosen for "choose a [land /
/// nonland] card name" (`kind`): the name of a card (not just a token)
/// with the stated characteristics. Judging those needs the named card's
/// definition: one the game's card table doesn't have refuses the choice
/// (`InvalidAction::MissingCards`, with its oracle id) until it's added.
pub(crate) fn chosen_card_name(
    s: &GameState,
    kind: &EnterChoiceKind,
    name: &str,
) -> Result<String, InvalidAction> {
    let bad = |reason: crate::i18n::Message| InvalidAction::InvalidChoice { reason };
    let Some(n) = card_name_meant(s, name) else {
        return Err(bad(crate::i18n::msg!("errors-not-card-name", name = name)));
    };
    // Rule 201.4a: the name of a card with the characteristics asked for.
    let (has, what): (fn(&CardDefinition) -> bool, crate::i18n::Message) = match kind {
        EnterChoiceKind::NonlandCardName => {
            (|c| !c.is_land(), crate::i18n::msg!("errors-a-nonland-card"))
        }
        EnterChoiceKind::LandCardName => (|c| c.is_land(), crate::i18n::msg!("errors-a-land-card")),
        EnterChoiceKind::CreatureCardName => (
            |c| c.is_creature(),
            crate::i18n::msg!("errors-a-creature-card"),
        ),
        EnterChoiceKind::ArtifactCardName => (
            |c| c.has_type(crate::card::CardType::Artifact),
            crate::i18n::msg!("errors-a-artifact-card"),
        ),
        EnterChoiceKind::NonbasicLandCardName => (
            |c| c.is_land() && !c.supertypes.contains(&crate::card::Supertype::Basic),
            crate::i18n::msg!("errors-a-nonbasic-land-card"),
        ),
        EnterChoiceKind::NotBasicLandCardName | EnterChoiceKind::SecondCardName => (
            |c| !(c.is_land() && c.supertypes.contains(&crate::card::Supertype::Basic)),
            crate::i18n::msg!("errors-a-not-basic-land-card"),
        ),
        EnterChoiceKind::NonartifactNonlandCardName => (
            |c| !c.is_land() && !c.has_type(crate::card::CardType::Artifact),
            crate::i18n::msg!("errors-a-nonartifact-nonland-card"),
        ),
        EnterChoiceKind::NoncreatureNonlandCardName => (
            |c| !c.is_land() && !c.is_creature(),
            crate::i18n::msg!("errors-a-noncreature-nonland-card"),
        ),
        _ => return Ok(n),
    };
    // Rules 712.16 / 201.4d: the name of either face; that face is what
    // must have the characteristics. Rules 201.4f / 716.5 / 721.5 / 723.5:
    // an adventurer's, omen's or preparation card's alternative name, with
    // the alternative characteristics that go with it.
    let face = s
        .card_table
        .iter()
        .map(|(_, c)| c)
        .filter(|c| !c.is_token)
        .find_map(|c| c.named_faces().find(|f| f.name == n).cloned());
    if face.is_none()
        && let Some(id) = crate::registry::card_named(&n).and_then(|c| c.oracle_id)
    {
        return Err(InvalidAction::MissingCards { cards: vec![id] });
    }
    match face.filter(has) {
        Some(card) => Ok(card.name),
        None => Err(bad(crate::i18n::msg!(
            "errors-not-name-of",
            name = name,
            what = what
        ))),
    }
}
