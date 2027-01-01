//! Mana abilities, activated and triggered (rule 605).

use super::{ActivationThrough, activate_ability_through, objects_paid};
use crate::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use crate::action::{AdditionalCost, Payment};
use crate::effect::Effect;
use crate::engine::ask::{Shown, ask, option_of};
use crate::engine::asker::Asker;
use crate::engine::resolve::execute;
use crate::engine::{targets, triggers};
use crate::error::InvalidAction;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaType, ManaUnit};
use crate::object::GameObject;
use crate::state::{Decision, GameState, ResolutionContext};
use crate::target::Target;
use crate::zone::Zone;

/// Rules 602.2 / 602.1b: whether the ability lets `player` activate an
/// ability `ability` of the permanent `obj`.
pub(crate) fn is_activator(
    s: &GameState,
    obj: &GameObject,
    ability: &ActivatedAbility,
    player: PlayerId,
) -> bool {
    use crate::ability::Activator;
    match ability.activator {
        Activator::Controller => {
            obj.controller == player || may_tap_for_mana(s, obj, ability, player)
        }
        Activator::AnyPlayer => true,
        Activator::Owner => obj.owner == player,
        Activator::Opponents => {
            GameState::who_ok(crate::ability::Who::Opponent, player, obj.controller)
        }
        Activator::Player(who) => {
            let mut ctx = ResolutionContext::new(obj.controller, obj.id);
            ctx.granted_by = ability.granted_by;
            crate::engine::resolve::players(s, &ctx, who).contains(&player)
        }
    }
}

/// Rules 602.1b / 106.12: whether an effect lets `player` tap `obj`, which
/// another player controls, for mana with this mana ability
/// (`StaticAbility::TapForMana`).
fn may_tap_for_mana(
    s: &GameState,
    obj: &GameObject,
    ability: &ActivatedAbility,
    player: PlayerId,
) -> bool {
    ability.mana_ability
        && ability.costs.contains(&Cost::Tap)
        && obj.is_on_battlefield()
        && s.static_sources()
            .filter(|src| src.controller == player)
            .any(|src| {
                s.active_statics(src).iter().any(|st| {
                    matches!(st, StaticAbility::TapForMana { filter, .. }
                        if targets::object_matches(s, filter, obj.id, Asker::new(player, Some(src.id))))
                })
            })
}

/// Rule 106.6: whether mana `player` gets by tapping `source` for mana may be
/// spent only to cast spells: another player controls it (or did, as it last
/// existed), and that's what the effect letting them tap it says.
pub(crate) fn tapped_mana_is_for_spells(s: &GameState, player: PlayerId, source: ObjectId) -> bool {
    s.last_known_object(source)
        .is_some_and(|o| o.controller != player)
        && {
            let _layers = s.layer_session();
            s.static_sources()
                .filter(|src| src.controller == player)
                .any(|src| {
                    s.active_statics(src).iter().any(|st| {
                        matches!(
                            st,
                            StaticAbility::TapForMana {
                                spells_only: true,
                                ..
                            }
                        )
                    })
                })
        }
}

/// Looks up an activated ability of a permanent the player controls. Rule
/// 602.1c: only activated abilities can be activated.
pub(crate) fn activated_ability(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    index: usize,
) -> Result<ActivatedAbility, InvalidAction> {
    let _layers = s.layer_session();
    let obj = s
        .object(source)
        .ok_or(InvalidAction::NoSuchObject(source))?;
    // Rules 113.6 / 113.6b: abilities of a card in a graveyard that say so work from
    // there ("from your graveyard"); everything else only on the battlefield.
    let abilities = s.ability_list(source);
    // Rules 702.6a / 702.29a / 702.128a: keywords that are activated
    // abilities, on the object as it is now.
    let keyword_form = match abilities.get(index) {
        Some(Ability::Activated(_)) | None => None,
        Some(other) => s
            .characteristics_arc(source)
            .and_then(|card| crate::mechanics::activated_form(other, &card)),
    };
    let from_graveyard = match abilities.get(index) {
        Some(Ability::Activated(a)) => a.from_graveyard,
        _ => keyword_form.as_ref().is_some_and(|a| a.from_graveyard),
    };
    // Rule 113.6b: one that says it works in exile ("activate only if this
    // card is exiled"), printed or granted to the card there.
    let from_exile = matches!(abilities.get(index), Some(Ability::Activated(a)) if a.from_exile);
    // Rule 113.6b: one that works in the command zone, there only or, for
    // one that works in a hand too (commander ninjutsu, 702.49d), in both.
    let from_command = match abilities.get(index) {
        Some(Ability::Activated(a)) => a.from_command,
        _ => keyword_form.as_ref().is_some_and(|a| a.from_command),
    };
    // Rule 702.29a: cycling functions only while the card is in its
    // owner's hand; 113.6j: so does any ability whose cost ("discard this
    // card") can't be paid on the battlefield.
    let from_hand = abilities
        .get(index)
        .is_some_and(crate::mechanics::functions_only_from_hand)
        || matches!(abilities.get(index), Some(Ability::Activated(a)) if a.functions_only_from_hand());
    if from_command && obj.zone == Zone::Command {
        // Rule 113.6b: a card in the command zone; its owner activates it.
        if obj.owner != player {
            return Err(InvalidAction::NotController {
                player,
                object: source,
            });
        }
    } else if from_hand {
        if obj.zone != Zone::Hand(player) {
            return Err(InvalidAction::WrongZone { object: source });
        }
    } else if from_graveyard || from_exile {
        // Rules 113.6b / 113.6k: the zones it says it works in, one or both
        // ("return this card from your graveyard or from exile"): its
        // owner's graveyard, or a face-up card in exile.
        let works_here = match obj.zone {
            Zone::Graveyard(_) => from_graveyard && obj.zone == Zone::Graveyard(player),
            Zone::Exile => from_exile && !obj.face_down,
            _ => false,
        };
        if !works_here {
            return Err(InvalidAction::WrongZone { object: source });
        }
        if obj.owner != player {
            return Err(InvalidAction::NotController {
                player,
                object: source,
            });
        }
    } else if from_command {
        // Not in the command zone (above).
        return Err(InvalidAction::WrongZone { object: source });
    } else if obj.zone == Zone::Command && !obj.is_card_in_command_zone() {
        // Rules 113.1b / 114.4: an ability a player has ("until end of
        // turn, any time you could activate a mana ability, you may pay 1
        // life. If you do, add {C}") is kept on an object in the command
        // zone, like an emblem's, and only that player activates it.
        // A card there isn't one of them (113.6).
        if obj.controller != player {
            return Err(InvalidAction::NotController {
                player,
                object: source,
            });
        }
    } else {
        // Rule 113.6g: a spell's ability that says it works on the stack.
        let from_stack =
            matches!(abilities.get(index), Some(Ability::Activated(a)) if a.from_stack);
        let works_here = match from_stack {
            true => obj.zone == Zone::Stack,
            false => obj.is_on_battlefield(),
        };
        if !works_here {
            return Err(InvalidAction::WrongZone { object: source });
        }
        // Rules 602.2 / 602.1a: only the controller may activate, and pays,
        // unless an activation instruction says who may (602.1b: "any
        // player may activate this ability", "only this creature's owner
        // may activate this ability"). Rules 301.5d / 303.4e: an Aura's or
        // Equipment's abilities belong to its controller; an ability it
        // grants to the permanent it's attached to belongs to that
        // permanent's controller.
        let allowed = match abilities.get(index) {
            Some(Ability::Activated(a)) => is_activator(s, obj, a, player),
            _ => obj.controller == player,
        };
        if !allowed {
            return Err(InvalidAction::NotController {
                player,
                object: source,
            });
        }
    }
    match abilities.get(index) {
        Some(Ability::Activated(a)) => Ok(a.clone()),
        _ => keyword_form.ok_or(InvalidAction::NoSuchActivatedAbility {
            object: source,
            index,
        }),
    }
}

/// Rules 106.7 / 602.2b: the objects that pay the cost of `source`'s mana
/// ability as `player` activates it, for one adding mana of a type they could produce ("the
/// sacrificed land"): those `payment` names or, with no payment, each one
/// that could be named. Empty for an ability that isn't about them.
pub(crate) fn objects_paying(
    s: &GameState,
    player: PlayerId,
    source: ObjectId,
    ability: &ActivatedAbility,
    payment: Option<&Payment>,
) -> Vec<ObjectId> {
    use crate::effect::{ManaProduce, Objects};
    if !matches!(
        ability.effect.mana_produced(),
        Some(ManaProduce::CouldProduce { of, .. }) if !matches!(of, Objects::Matching(_))
    ) {
        return vec![];
    }
    if let Some(payment) = payment {
        return payment
            .additional
            .iter()
            .flat_map(|c| match c {
                AdditionalCost::Sacrifice(id) | AdditionalCost::Exile(id) => vec![*id],
                AdditionalCost::Untap(ids) | AdditionalCost::Tap(ids) => ids.clone(),
                _ => vec![],
            })
            .collect();
    }
    if s.object(source).is_none() {
        return vec![];
    }
    crate::queries::cost_choices(s, player, source, &ability.costs)
        .into_iter()
        .flat_map(|c| c.candidates)
        .collect()
}

/// An "Add {A} or {B}" ability needs a choice among its options. Returns
/// the colors of an "any combination" ability's mana (`combination`).
#[allow(clippy::too_many_arguments)]
pub(super) fn check_mana_choice(
    s: &GameState,
    ability: &ActivatedAbility,
    choice: Option<ManaType>,
    mut combination: Vec<ManaType>,
    source: ObjectId,
    player: PlayerId,
    x: u32,
    payment: &Payment,
) -> Result<Vec<ManaType>, InvalidAction> {
    let _layers = s.layer_session();
    // Rules 106.1a / 605.3b: "N mana in any combination of colors" needs
    // the color of each, chosen as it's activated; rule 107.3a: N may be
    // the X announced for its cost ("remove X storage counters: add X
    // mana in any combination of colors").
    if let Some(crate::effect::ManaProduce::AnyCombination {
        count,
        options,
        colors_of,
    }) = ability.effect.mana_produced()
    {
        let options = s.combination_types(
            options,
            colors_of.as_ref(),
            Asker::new(player, Some(source)),
        );
        // Rule 106.5: with no color to choose, it adds no mana.
        let n = if options.is_empty() {
            0
        } else {
            let mut ctx = ResolutionContext::new(player, source);
            ctx.x = x;
            crate::engine::resolve::amount(s, &ctx, count).max(0) as usize
        };
        // Rule 106.12b: "it produces mana of a color of your choice
        // instead": that choice is made, not these.
        if !options.is_empty() && !s.replaced_mana_choices(player, source, ability).is_empty() {
            combination = vec![options[0]; n];
        }
        if combination.len() != n || combination.iter().any(|m| !options.contains(m)) {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-mana-combination",
                    card = crate::error::object_name(s, source),
                    count = n
                ),
            });
        }
    }
    // Rule 106.1a: "two mana of different colors": those the payment names; if
    // it names none, they're asked for as the ability resolves.
    if let Some(crate::effect::ManaProduce::DifferentColors { options, counts }) =
        ability.effect.mana_produced()
    {
        // Rule 106.12b: as above.
        if !s.replaced_mana_choices(player, source, ability).is_empty() {
            combination = crate::effect::different_colors(options, counts)
                .into_iter()
                .next()
                .unwrap_or_default();
        }
        if !combination.is_empty()
            && !crate::effect::is_of_different_colors(&combination, options, counts)
        {
            return Err(InvalidAction::InvalidChoice {
                reason: crate::i18n::msg!(
                    "errors-mana-different-colors",
                    card = crate::error::object_name(s, source),
                    count = counts.iter().sum::<u32>()
                ),
            });
        }
    }
    // "Add {B} or {R}" / "one mana of any color" needs the player's
    // choice. Rule 106.7: "any color that [a land an opponent controls]
    // could produce" offers what those permanents could produce right now;
    // with nothing to offer, the ability adds no mana (106.5) and needs no
    // choice.
    let paid = objects_paying(s, player, source, ability, Some(payment));
    let options = s.mana_choices_for(player, source, ability, &paid);
    if !options.is_empty() && !choice.is_some_and(|m| options.contains(&m)) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-mana-choice",
                card = crate::error::object_name(s, source),
                kinds = crate::queries::describe::or_list(
                    &options.iter().map(|m| m.to_string()).collect::<Vec<_>>()
                )
            ),
        });
    }
    // Rule 106.12a: "add one mana of any type that land produced" after a
    // land that produced several types needs its controller's choice among
    // them, given with the land's activation.
    let types = triggered_type_choices(s, source, ability, player, &combination);
    if !types.is_empty() && !choice.is_some_and(|m| types.contains(&m)) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-triggered-mana-choice",
                kinds = crate::queries::describe::or_list(
                    &types.iter().map(|m| m.to_string()).collect::<Vec<_>>()
                )
            ),
        });
    }
    Ok(combination)
}

/// Rules 106.12a / 605.3b: the types `player` chooses among for the
/// triggered mana abilities that add "one mana of any type that land
/// produced", as `ability` of `source` is activated: the several types it
/// will produce (`combination`: the colors chosen for its own mana). Empty
/// when no such ability triggers or it produces only one type.
pub(crate) fn triggered_type_choices(
    s: &GameState,
    source: ObjectId,
    ability: &ActivatedAbility,
    player: PlayerId,
    combination: &[ManaType],
) -> Vec<ManaType> {
    use crate::effect::ManaProduce;
    if !ability.costs.contains(&Cost::Tap) {
        return vec![];
    }
    let kinds = match ability.effect.mana_produced() {
        Some(ManaProduce::Fixed(kinds)) => kinds.clone(),
        Some(ManaProduce::AnyCombination { .. } | ManaProduce::DifferentColors { .. }) => {
            combination.to_vec()
        }
        Some(each @ ManaProduce::EachColorAmong(_)) => {
            let mut kinds = vec![];
            if let Some(o) = s.object(source) {
                s.types_produced(each, o, &mut vec![], &mut kinds);
            }
            kinds.sort();
            kinds.dedup();
            kinds
        }
        // The rest produce one type.
        _ => return vec![],
    };
    // 106.12b: the mana it produces, replaced: all of one type after an
    // effect that changes its type.
    let mut types: Vec<ManaType> =
        crate::engine::replacement::possible_replaced_mana(s, source, player, true, kinds)
            .into_iter()
            .filter(|mana| mana.iter().any(|m| *m != mana[0]))
            .flatten()
            .collect();
    types.sort();
    types.dedup();
    if types.is_empty() {
        return types;
    }
    let asks = s.trigger_sources().any(|src| {
        s.ability_list(src.id).iter().any(|a| {
            matches!(a, Ability::Triggered(t)
            if triggers::triggers_on_tapping(s, t, src.id, src.controller, source, player, &types)
            && match t.effect.mana_produced() {
                Some(ManaProduce::OneOfTypesProduced) => true,
                // With no mana to add, there is no type to choose.
                Some(ManaProduce::AnyOfTypesProduced { count }) => {
                    let mut ctx = ResolutionContext::new(src.controller, src.id);
                    ctx.roles = crate::state::Roles {
                        object: Some(Target::Object(source)),
                        player: Some(player),
                        other: None,
                    };
                    crate::engine::resolve::amount(s, &ctx, count) > 0
                }
                _ => false,
            })
        })
    });
    if asks { types } else { vec![] }
}

/// Rules 106.12 / 106.12b: the mana `ability` of `source` makes as `player`
/// taps it for mana, with the type (`choice`) and colors (`combination`)
/// chosen for it, as far as it's known before it resolves; empty when it
/// has no {T} in its cost.
fn mana_made_by_tapping(
    s: &GameState,
    source: ObjectId,
    ability: &ActivatedAbility,
    player: PlayerId,
    choice: Option<ManaType>,
    combination: &[ManaType],
) -> Vec<ManaType> {
    use crate::effect::ManaProduce;
    if !ability.mana_ability || !ability.costs.contains(&Cost::Tap) {
        return vec![];
    }
    if !s.replaced_mana_choices(player, source, ability).is_empty() {
        return choice.into_iter().collect();
    }
    let kinds = match ability.effect.mana_produced() {
        Some(ManaProduce::Fixed(kinds)) => kinds.clone(),
        Some(ManaProduce::AnyCombination { .. } | ManaProduce::DifferentColors { .. }) => {
            combination.to_vec()
        }
        Some(
            ManaProduce::Choice { .. }
            | ManaProduce::ChoiceCounted { .. }
            | ManaProduce::ChoiceOrChosenColor { .. }
            | ManaProduce::CircledColors
            | ManaProduce::CouldProduce { .. },
        ) => choice.into_iter().collect(),
        // (As many as there are, counted as it resolves: any.)
        Some(ManaProduce::Per { mana, .. }) => vec![*mana],
        Some(other) => {
            let mut kinds = vec![];
            if let Some(o) = s.object(source) {
                s.types_produced(other, o, &mut vec![], &mut kinds);
            }
            kinds
        }
        None => vec![],
    };
    crate::engine::replacement::possible_replaced_mana(s, source, player, true, kinds)
        .pop_first()
        .unwrap_or_default()
}

/// Rules 605.3b / 605.4a: what the triggered mana abilities ask for as
/// `player` activates `ability` of `source`, with the type and colors
/// chosen for its own mana (`triggers::triggered_mana_asked`).
pub(crate) fn triggered_mana_asked(
    s: &GameState,
    source: ObjectId,
    ability: &ActivatedAbility,
    player: PlayerId,
    choice: Option<ManaType>,
    combination: &[ManaType],
) -> Vec<(ObjectId, Vec<ManaType>)> {
    let made = mana_made_by_tapping(s, source, ability, player, choice, combination);
    // Rule 106.12a: one that makes no mana triggers nothing.
    if made.is_empty() {
        return vec![];
    }
    triggers::triggered_mana_asked(s, source, player, &made)
}

/// Rules 605.1b / 605.4a: the permanents whose triggered mana ability says
/// `source`'s controller "may add" mana as `ability` taps it for mana: each
/// adds it unless declined (`AdditionalCost::DeclineTriggeredMana`).
pub(crate) fn optional_triggered_mana(
    s: &GameState,
    source: ObjectId,
    ability: &ActivatedAbility,
) -> Vec<ObjectId> {
    if !ability.mana_ability || !ability.costs.contains(&Cost::Tap) {
        return vec![];
    }
    let Some(player) = s.object(source).map(|o| o.controller) else {
        return vec![];
    };
    let _layers = s.layer_session();
    s.trigger_sources()
        .filter(|src| {
            s.ability_list(src.id).iter().any(|a| {
                matches!(a, Ability::Triggered(t)
                if triggers::may_add_mana(&t.effect)
                    && triggers::triggers_on_tapping(
                        s,
                        t,
                        src.id,
                        src.controller,
                        source,
                        player,
                        &ManaType::ALL,
                    ))
            })
        })
        .map(|src| src.id)
        .collect()
}

/// "[Player] plays that card if able. While doing so, the player can
/// activate mana abilities only if they're from [these] and only if mana
/// they produce is spent to [play it]": those sources, while `player` is
/// playing it.
pub(crate) fn forced_play_mana(
    s: &GameState,
    player: PlayerId,
) -> Option<&crate::target::ObjectFilter> {
    match &s.pending {
        Some(crate::state::Decision::EffectChoice {
            player: p,
            choice: crate::state::EffectChoice::CastIfAble { mana_from, .. },
        }) if *p == player => mana_from.as_ref(),
        _ => None,
    }
}

/// How much of the mana in `player`'s pool each source named in the payment
/// produced, before and after a cost is paid, to tell what's left unspent.
pub(crate) fn mana_left_from(s: &GameState, player: PlayerId, payment: &Payment) -> Vec<usize> {
    payment
        .mana_sources
        .iter()
        .map(|m| {
            s.player(player)
                .mana_pool
                .units
                .iter()
                .filter(|u| u.source == Some(m.source))
                .count()
        })
        .collect()
}

/// Rule 601.2g: activates the mana abilities named in the payment, adding
/// their mana to the pool (rule 118.2: a mana payment is a chance to
/// activate them; 118.3c: only those the player lists).
pub(crate) fn activate_mana_sources(
    s: &mut GameState,
    player: PlayerId,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    activate_mana_sources_paying(s, player, payment, false, false)
}

/// `activate_mana_sources` while paying for a spell or ability on the
/// stack, or as one resolves (`on_stack`): then no mana ability that may
/// be activated only as a sorcery can be (rule 602.5d).
pub(crate) fn activate_mana_sources_on_stack(
    s: &mut GameState,
    player: PlayerId,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    activate_mana_sources_paying(s, player, payment, false, true)
}

/// `activate_mana_sources` while paying for an ability; `exhaust_begun`:
/// it's an exhaust ability, so its player has begun to activate an
/// exhaust ability (rule 702.177b); `on_stack`: what's paid for is on the
/// stack (601.2a, 602.2a) or resolving.
///
/// Each source is activated like any mana ability (605.3a), paid for with
/// what its `ManaSource::costs` name and the mana in the pool as it stands,
/// one after another and before the payment's other costs (601.2g-h): what
/// one of them gave up pays for nothing else (118.3).
pub(super) fn activate_mana_sources_paying(
    s: &mut GameState,
    player: PlayerId,
    payment: &Payment,
    exhaust_begun: bool,
    on_stack: bool,
) -> Result<(), InvalidAction> {
    if payment.mana_sources.is_empty() {
        return Ok(());
    }
    // The objects to pay with, named while they're all there: refused by
    // name once a mana ability's cost has taken them.
    let names: Vec<(ObjectId, crate::i18n::Arg)> = payment
        .mana_sources
        .iter()
        .flat_map(|m| m.costs.iter().flat_map(objects_paid).chain([m.source]))
        .chain(payment.additional.iter().flat_map(objects_paid))
        .filter(|id| s.object(*id).is_some())
        .map(|id| (id, crate::error::object_name(s, id)))
        .collect();
    let still_there = |s: &GameState, ids: &[ObjectId]| match names
        .iter()
        .find(|(id, _)| ids.contains(id) && s.object(*id).is_none())
    {
        Some((_, name)) => Err(InvalidAction::CannotPayCost {
            reason: crate::i18n::msg!("errors-gone-for-mana", card = name.clone()),
        }),
        None => Ok(()),
    };
    // Rule 702.177b: an exhaust mana ability activated earlier in this
    // payment has begun one too.
    let mut exhaust_begun = exhaust_begun;
    // Rule 101.2: what their costs do isn't caused by what is resolving
    // while they're activated ("you may pay {2}").
    let resolving = s.resolving.take();
    for src in &payment.mana_sources {
        let paid_with: Vec<ObjectId> = src.costs.iter().flat_map(objects_paid).collect();
        still_there(s, &paid_with)?;
        still_there(s, &[src.source])?;
        if let Some(from) = forced_play_mana(s, player)
            && !targets::object_matches(s, from, src.source, Asker::new(player, None))
        {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!(
                    "errors-mana-only-from",
                    what = crate::queries::describe::describe_filter_plural(from)
                ),
            });
        }
        let ability = activated_ability(s, player, src.source, src.ability)?;
        if !ability.mana_ability {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!(
                    "errors-not-mana-ability",
                    index = src.ability,
                    card = crate::error::object_name(s, src.source)
                ),
            });
        }
        // Rules 602.5e / 605.3a: "activate only as an instant": only with
        // priority, not while paying a cost.
        if ability.only_as_instant {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!(
                    "errors-mana-ability-not-now",
                    card = crate::error::object_name(s, src.source)
                ),
            });
        }
        // Its costs are named with it; its choices (605.3b: the colors, X,
        // a player) with the whole payment, by source and ability.
        if src
            .costs
            .iter()
            .any(|c| mana_ability_choice_of(c).is_some())
        {
            return Err(InvalidAction::CannotPayCost {
                reason: crate::i18n::msg!("errors-ability-cost-extras"),
            });
        }
        let additional = payment
            .additional
            .iter()
            .filter(|c| mana_ability_choice_of(c) == Some(src.source))
            .chain(&src.costs)
            .cloned()
            .collect();
        activate_ability_through(
            s,
            player,
            src.source,
            src.ability,
            vec![],
            &Payment {
                additional,
                phyrexian_life: src.life,
                ..Payment::default()
            },
            src.mana_choice,
            // Rules 107.3a / 605.3b: the X chosen for its cost.
            mana_ability_x(payment, src.source, src.ability),
            None,
            ActivationThrough::WhilePaying {
                exhaust_begun,
                on_stack,
            },
        )?;
        exhaust_begun |= ability.exhaust;
    }
    s.resolving = resolving;
    let paid_with: Vec<ObjectId> = payment.additional.iter().flat_map(objects_paid).collect();
    still_there(s, &paid_with)
}

/// Rules 116.2 / 118.3: a special action is taken with `object` (exiled,
/// turned face up, unlocked) once its cost is paid, so a mana ability that
/// paid for it can't have taken that object.
pub(crate) fn check_not_given_up(s: &GameState, object: ObjectId) -> Result<(), InvalidAction> {
    if s.object(object).is_some() {
        return Ok(());
    }
    Err(InvalidAction::CannotPayCost {
        reason: crate::i18n::msg!(
            "errors-gone-for-mana",
            card = crate::error::object_name(s, object)
        ),
    })
}

/// Rule 605.3b: for an entry that isn't a cost but a choice made as a mana
/// ability is activated, the ability's source.
pub(crate) fn mana_ability_choice_of(cost: &AdditionalCost) -> Option<ObjectId> {
    match cost {
        AdditionalCost::ManaCombination { source, .. }
        | AdditionalCost::OwnManaChoice { source, .. }
        | AdditionalCost::DeclineTriggeredMana { source, .. }
        | AdditionalCost::TriggeredManaChoice { source, .. }
        | AdditionalCost::ManaAbilityX { source, .. }
        | AdditionalCost::ManaAbilityPlayer { source, .. }
        | AdditionalCost::ManaAbilityChoice { source, .. } => Some(*source),
        _ => None,
    }
}

/// Rules 605.3b / 106.12: a mana ability resolves at once. One with {T} in
/// its cost taps its permanent "for mana": replacement effects on that
/// modify the mana it produces as it resolves (106.12b, in the effect), and
/// abilities that trigger on it (106.12a) are triggered mana abilities
/// (605.1b) that resolve right after it, also without the stack.
#[allow(clippy::too_many_arguments)]
pub(super) fn resolve_mana_ability(
    s: &mut GameState,
    player: PlayerId,
    source: ObjectId,
    index: usize,
    ability: &ActivatedAbility,
    mana_choice: Option<ManaType>,
    combination: Vec<ManaType>,
    x: u32,
    chosen_player: Option<PlayerId>,
    chosen_objects: Vec<ObjectId>,
    own_choice: Option<ManaType>,
    triggered_choices: TriggeredManaChoices,
    paid_for_cost: Vec<ObjectId>,
) {
    // Rule 109.4a: the player activating a mana ability controls it.
    let mut ctx = ResolutionContext::new(player, source);
    ctx.ability_index = Some(index);
    ctx.ability_identity = Some(s.ability_identity(source, index));
    // Rule 107.3a: X as chosen for its cost.
    ctx.x = x;
    // Rules 605.3b / 608.2h: the objects that paid its cost ("the
    // sacrificed artifact's mana value"), as they last existed.
    ctx.paid_for_cost = paid_for_cost;
    // Rule 106.12b: the same type for a replacement effect that has its
    // player choose, unless the ability's own choice was named apart.
    ctx.mana_choice = mana_choice;
    ctx.replaced_mana_choice = mana_choice;
    ctx.mana_combination = combination;
    ctx.mana_player = chosen_player;
    // Rule 605.3b: its choice of objects, made with the activation.
    ctx.mana_chosen = Some(chosen_objects);
    ctx.tapped_for_mana = ability.costs.contains(&Cost::Tap);
    ctx.granted_by = ability.granted_by;
    if own_choice.is_some() {
        ctx.mana_choice = own_choice;
    }
    // Rule 605.3b: what it asks as it resolves ("unless any player pays
    // {1}") is asked now.
    let done = execute(s, &ability.effect, &ctx);
    mana_ability_resolved(s, &done, index, mana_choice, &triggered_choices);
}

/// Once the mana ability `index` of `done.source` has resolved, as `done`
/// says (rules 608.2p, 106.12a).
fn mana_ability_resolved(
    s: &mut GameState,
    done: &ResolutionContext,
    index: usize,
    mana_choice: Option<ManaType>,
    triggered_choices: &TriggeredManaChoices,
) {
    let (source, player) = (done.source, done.controller);
    let identity = Some(s.ability_identity(source, index));
    // Rule 608.2p: abilities that trigger on it resolving trigger now,
    // knowing how much mana it produced.
    triggers::fire(
        s,
        crate::event::GameEvent::ManaAbilityResolved {
            source,
            amount: done.mana_produced.len() as i32,
            index: Some(index),
            identity,
        },
    );
    // Rule 106.12a: it triggers when the ability resolves and produces mana,
    // also when its cost sacrificed the permanent as it tapped it (a
    // Treasure): the ability exists apart from its source, whose last
    // known information then stands for it (113.7a).
    let was_permanent = s.object(source).is_some_and(|o| o.is_on_battlefield())
        || s.last_known
            .get(&source)
            .is_some_and(|o| o.zone == Zone::Battlefield);
    if !done.mana_produced.is_empty() && was_permanent {
        triggers::made_mana(
            s,
            source,
            // "Choose a player. That player adds ...".
            done.mana_player.unwrap_or(player),
            &done.mana_produced,
            done.tapped_for_mana.then_some(player),
            mana_choice,
            triggered_choices,
        );
    }
}

/// Rules 605.3b / 605.4a: the choices for the triggered mana abilities that
/// trigger as a permanent is tapped for mana, made with its activation.
#[derive(Clone, Debug, Default)]
pub(crate) struct TriggeredManaChoices {
    /// The mana chosen, in order (`AdditionalCost::TriggeredManaChoice`).
    pub mana: Vec<ManaType>,
    /// The permanents whose "may add" is declined
    /// (`AdditionalCost::DeclineTriggeredMana`).
    pub declined: Vec<ObjectId>,
}

/// Rules 106.1a / 605.3b: the mana the payment names for the triggered mana
/// abilities that trigger as `source` is tapped for mana.
pub(super) fn triggered_mana_choices(payment: &Payment, source: ObjectId) -> TriggeredManaChoices {
    TriggeredManaChoices {
        mana: triggered_mana_named(payment, source),
        declined: payment
            .additional
            .iter()
            .filter_map(|c| match c {
                AdditionalCost::DeclineTriggeredMana { source: s, by } if *s == source => Some(*by),
                _ => None,
            })
            .collect(),
    }
}

fn triggered_mana_named(payment: &Payment, source: ObjectId) -> Vec<ManaType> {
    payment
        .additional
        .iter()
        .find_map(|c| match c {
            AdditionalCost::TriggeredManaChoice { source: s, mana } if *s == source => {
                Some(mana.clone())
            }
            _ => None,
        })
        .unwrap_or_default()
}

/// Rules 605.3b / 106.12b: the ability's own choice of mana where a
/// replacement effect's is `mana_choice` (`GameState::own_mana_choices`):
/// the one the payment names, else the type making the most mana.
pub(super) fn own_mana_choice(
    s: &GameState,
    player: PlayerId,
    payment: &Payment,
    source: ObjectId,
    index: usize,
    ability: &ActivatedAbility,
) -> Result<Option<ManaType>, InvalidAction> {
    let _layers = s.layer_session();
    let options = s.own_mana_choices(player, source, ability);
    let named = payment.additional.iter().find_map(|c| match c {
        AdditionalCost::OwnManaChoice {
            source: s,
            ability: a,
            mana,
        } if *s == source && *a == index => Some(*mana),
        _ => None,
    });
    match named {
        None => Ok(options.first().copied()),
        Some(m) if options.contains(&m) => Ok(Some(m)),
        Some(_) => Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-mana-choice",
                card = crate::error::object_name(s, source),
                kinds = crate::queries::describe::or_list(
                    &options.iter().map(|m| m.to_string()).collect::<Vec<_>>()
                )
            ),
        }),
    }
}

/// Rules 605.3a / 106.4: the player the payment names for a mana ability
/// of `source` that adds mana for a chosen player (none: its controller).
/// It must be a player in the game, and the ability must choose one.
pub(super) fn mana_ability_player(
    s: &GameState,
    payment: &Payment,
    source: ObjectId,
    ability: usize,
) -> Result<Option<PlayerId>, InvalidAction> {
    let Some(player) = payment.additional.iter().find_map(|c| match c {
        AdditionalCost::ManaAbilityPlayer {
            source: s,
            ability: a,
            player,
        } if *s == source && *a == ability => Some(*player),
        _ => None,
    }) else {
        return Ok(None);
    };
    let chooses = s
        .ability_list(source)
        .get(ability)
        .is_some_and(|a| matches!(a, Ability::Activated(a) if chooses_mana_player(a)));
    if !chooses || !s.players_in_game().any(|p| p == player) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-mana-player-choice"),
        });
    }
    Ok(Some(player))
}

/// Rules 605.3a / 106.4: the mana a mana ability `player` activates adds,
/// when it adds it for another player, who chooses it ("that player adds one
/// mana of any color they choose"): they're asked, and the action can't
/// already name it. Else the choice the action names.
pub(super) fn mana_chosen(
    s: &mut GameState,
    payment: &Payment,
    player: PlayerId,
    source: ObjectId,
    ability: usize,
    named: Option<ManaType>,
) -> Result<Option<ManaType>, InvalidAction> {
    let Some(chooser) = mana_ability_player(s, payment, source, ability)?.filter(|p| *p != player)
    else {
        return Ok(named);
    };
    let options = match s.ability_list(source).get(ability) {
        Some(Ability::Activated(a)) => s.mana_choices_of_ability(player, source, a),
        _ => vec![],
    };
    if options.len() < 2 {
        return Ok(named);
    }
    if named.is_some() {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-chosen-player-chooses-mana"),
        });
    }
    let question = Decision::ChooseManaForChosenPlayer {
        player: chooser,
        activator: player,
        source,
        ability,
        options: options.clone(),
    };
    let chosen = ask(s, question, Shown::BeforeTheAction, |_, answer| {
        option_of(&options, answer)
    });
    // (Any, until they have.)
    Ok(chosen.or(options.first().copied()))
}

/// Rule 605.3b: the objects the payment names for the choice a mana
/// ability of `source` makes as it resolves (its `Effect::ChooseObjects`):
/// each one it could choose, different, no more than it chooses, and as
/// many as it must; none named, none chosen (when it may choose none).
pub(super) fn mana_ability_choice(
    s: &GameState,
    payment: &Payment,
    player: PlayerId,
    source: ObjectId,
    ability: usize,
    activated: &ActivatedAbility,
) -> Result<Vec<ObjectId>, InvalidAction> {
    let named = payment.additional.iter().find_map(|c| match c {
        AdditionalCost::ManaAbilityChoice {
            source: s,
            ability: a,
            objects,
        } if *s == source && *a == ability => Some(objects.clone()),
        _ => None,
    });
    let bad = || InvalidAction::InvalidChoice {
        reason: crate::i18n::msg!("errors-no-mana-object-choice"),
    };
    let Some(Effect::ChooseObjects {
        filter,
        count,
        up_to,
        ..
    }) = mana_ability_choose(activated)
    else {
        return match named {
            Some(_) => Err(bad()),
            None => Ok(vec![]),
        };
    };
    let named = named.unwrap_or_default();
    let candidates = s.objects_matching(filter, player, Some(source));
    let count = s.evaluate_amount(count, player, Some(source)).max(0) as usize;
    let must = if *up_to {
        0
    } else {
        count.min(candidates.len())
    };
    let distinct = named
        .iter()
        .enumerate()
        .all(|(i, id)| !named[..i].contains(id));
    if !distinct
        || named.len() > count
        || named.len() < must
        || named.iter().any(|id| !candidates.contains(id))
    {
        return Err(bad());
    }
    Ok(named)
}

/// Rule 605.3b: the choice of objects a mana ability makes as it resolves,
/// if it makes one.
pub(crate) fn mana_ability_choose(ability: &ActivatedAbility) -> Option<&Effect> {
    fn find(effect: &Effect) -> Option<&Effect> {
        match effect {
            Effect::Sequence(effects) => effects.iter().find_map(find),
            e @ Effect::ChooseObjects { .. } => Some(e),
            _ => None,
        }
    }
    if ability.mana_ability {
        find(&ability.effect)
    } else {
        None
    }
}

/// Whether this is a mana ability whose mana goes to a player its
/// controller chooses (`PlayerRef::ChosenForManaAbility`, rule 106.4).
pub(crate) fn chooses_mana_player(ability: &ActivatedAbility) -> bool {
    fn names(effect: &Effect) -> bool {
        match effect {
            Effect::Sequence(effects) => effects.iter().any(names),
            Effect::ForEachPlayer { players, .. } => {
                *players == crate::effect::PlayerRef::ChosenForManaAbility
            }
            _ => false,
        }
    }
    ability.mana_ability && names(&ability.effect)
}

/// Rules 107.3a / 605.3b: the X the payment names for the cost of a mana
/// ability of `source` activated while paying (0 if none).
fn mana_ability_x(payment: &Payment, source: ObjectId, ability: usize) -> u32 {
    payment
        .additional
        .iter()
        .find_map(|c| match c {
            AdditionalCost::ManaAbilityX {
                source: s,
                ability: a,
                x,
            } if *s == source && *a == ability => Some(*x),
            _ => None,
        })
        .unwrap_or(0)
}

/// Rules 106.1a / 605.3b: the colors the payment names for an "any
/// combination of colors" mana ability of `source`.
pub(super) fn mana_combination(
    payment: &Payment,
    source: ObjectId,
    ability: usize,
) -> Vec<ManaType> {
    payment
        .additional
        .iter()
        .find_map(|c| match c {
            AdditionalCost::ManaCombination {
                source: s,
                ability: a,
                mana,
            } if *s == source && *a == ability => Some(mana.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

/// Rules 601.2h / 106.3: the sources of the mana `spent`, each as it is
/// now or, if it has left the battlefield (sacrificed for the mana), as it
/// last existed there (113.7a / 608.2h).
pub(super) fn mana_spent_from(
    s: &GameState,
    spent: &[ManaUnit],
) -> Vec<crate::object::ManaSpentFrom> {
    let _layers = s.layer_session();
    let mut out: Vec<crate::object::ManaSpentFrom> = vec![];
    for source in spent.iter().filter_map(|u| u.source) {
        if let Some(entry) = out.iter_mut().find(|e| e.source == source) {
            entry.amount += 1;
            continue;
        }
        let as_spent = match s.object(source) {
            Some(o) => s
                .characteristics_arc(source)
                .map(|card| (card, o.controller)),
            None => s
                .last_known
                .get(&source)
                .map(|o| (o.card.clone(), o.controller)),
        };
        if let Some((card, controller)) = as_spent {
            out.push(crate::object::ManaSpentFrom {
                source,
                as_spent: crate::event::LastKnown::new(card.clone(), controller, card.is_token),
                amount: 1,
            });
        }
    }
    out
}
