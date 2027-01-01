//! Emblems, and abilities that players are given (rule 114).

use super::end_effects_where;
use crate::ability::{Ability, StaticAbility};
use crate::card::CardDefinition;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;
use crate::state::{ContinuousEffectKind, Duration, GameState};
use crate::zone::Zone;

/// Rules 114.1-114.3 / 114.2: an emblem is an object in the command zone
/// with the given abilities, owned and controlled by `player`; it never
/// leaves. Rule 114.5: it has no card type and isn't a permanent.
pub(crate) fn create_emblem(
    s: &mut GameState,
    player: PlayerId,
    name: &str,
    abilities: Vec<Ability>,
) -> ObjectId {
    let mut card = CardDefinition::artifact_token(name, &[]);
    card.types = vec![];
    card.abilities = abilities.into();
    // Rule 114.1: an emblem is not a token, so it doesn't cease to exist
    // outside the battlefield (704.5d).
    card.is_token = false;
    let id = s.new_object(card, player, Zone::Command);
    let origin = s.resolving_origin();
    if let Some(o) = s.object_mut(id) {
        o.origin = origin;
    }
    s.command.push(id);
    s.log(msg!(
        "log-gets-emblem",
        player = s.player_arg(player),
        id = id.to_string()
    ));
    id
}

/// Rules 113.1b / 611.2a: `player` has these abilities until end of turn (or
/// as long as what gave them says instead: `ContinuousEffect::duration`).
/// They're kept on an object in the command zone, like an emblem's (114.4),
/// which goes as the effect ends (`end_effects_where`). `about`: the objects
/// they say something of, if any (`SourceRelation::WhatItsAbout`).
pub(crate) fn grant_player_abilities(
    s: &mut GameState,
    player: PlayerId,
    abilities: Vec<Ability>,
    about: Vec<ObjectId>,
) -> ObjectId {
    // Named after what gave them, as their triggers and costs are.
    let origin = s.resolving_origin();
    let name = origin
        .as_ref()
        .map_or(crate::i18n::NAME_PLAYER_EFFECTS, |o| &o.name);
    let mut card = CardDefinition::artifact_token(name, &[]);
    card.types = vec![];
    // Recorded solutions name objects by number: these took none when they
    // were recorded, and an ability a player has did.
    let unnumbered = !about.is_empty()
        || matches!(
            &abilities[..],
            [Ability::Static(
                StaticAbility::AdditionalLand
                    | StaticAbility::ChoosesOpponentsBlocks
                    | StaticAbility::ChoosesOpponentsAttackers
                    | StaticAbility::BlockersInRandomPiles
                    | StaticAbility::CastWhileSearchingLibrary
                    | StaticAbility::AttackingPlayerChoosesBlocks
                    | StaticAbility::DamageCantBePrevented { .. }
                    | StaticAbility::LegendRuleDoesntApply { .. }
                    | StaticAbility::MaximumHandSizeChange(_)
                    | StaticAbility::Replace { .. }
                    | StaticAbility::Restriction { .. }
            )]
        )
        || abilities
            == [Ability::Static(StaticAbility::cant_gain_life(
                crate::ability::Who::Any,
            ))];
    card.abilities = abilities.into();
    card.is_token = false;
    let id = if unnumbered {
        s.new_rule_holder(card, player)
    } else {
        s.new_object(card, player, Zone::Command)
    };
    if let Some(o) = s.object_mut(id) {
        o.gives_player_abilities = true;
        o.origin = origin.clone();
    }
    s.command.push(id);
    let timestamp = s.next_timestamp;
    s.next_timestamp += 1;
    s.continuous_effects.push(crate::state::ContinuousEffect {
        origin,
        kind: ContinuousEffectKind::PlayerAbilities { holder: id },
        affected: about,
        duration: Duration::UntilEndOfTurn,
        timestamp,
        key: None,
    });
    id
}

/// `old`, which has just left the battlefield as `was`, may say that an
/// effect of its static abilities continues until end of turn
/// (`StaticAbility::ContinuesUntilEndOfTurn`): in the order it had (rule
/// 613.7a).
pub(super) fn effects_continue(s: &mut GameState, old: &GameObject, was: &CardDefinition) {
    let continuing: Vec<Ability> = was
        .abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Static(StaticAbility::ContinuesUntilEndOfTurn { effect }) => {
                Some(Ability::Static((**effect).clone()))
            }
            _ => None,
        })
        .collect();
    if continuing.is_empty() {
        return;
    }
    let origin = crate::state::EffectOrigin {
        source: old.id,
        name: old.display_name().to_string(),
        oracle_id: old.card.oracle_id.clone(),
        text: None,
    };
    let holder = grant_player_abilities(s, old.controller, continuing, vec![]);
    if let Some(o) = s.object_mut(holder) {
        o.timestamp = old.timestamp;
        std::sync::Arc::make_mut(&mut o.card).name = origin.name.clone();
        o.origin = Some(origin.clone());
    }
    for e in &mut s.continuous_effects {
        if e.kind == (ContinuousEffectKind::PlayerAbilities { holder }) {
            e.origin = Some(origin.clone());
        }
    }
}

/// An effect that goes on apart from the one it's a copy of (the objects it
/// affects no longer share its duration) keeps what it gives on a holder of
/// its own, which goes with it (`end_effects_where`).
pub(crate) fn rule_holder_apart(s: &mut GameState, e: &mut crate::state::ContinuousEffect) {
    if let ContinuousEffectKind::PlayerAbilities { holder } = &mut e.kind
        && let Some(o) = s.object(*holder).cloned()
    {
        let id = s.new_rule_holder((*o.card).clone(), o.controller);
        if let Some(apart) = s.object_mut(id) {
            apart.gives_player_abilities = true;
            apart.origin = o.origin;
        }
        s.command.push(id);
        *holder = id;
    }
}

/// `grant_player_abilities` for one rule about one object, `about`
/// (`ObjectFilter::them()` in it), for that long.
pub(crate) fn rule_about(
    s: &mut GameState,
    player: PlayerId,
    rule: StaticAbility,
    about: ObjectId,
    duration: Duration,
) {
    grant_player_abilities(s, player, vec![Ability::Static(rule)], vec![about]);
    if let Some(e) = s.continuous_effects.last_mut() {
        e.duration = duration;
    }
}

/// Whether `id` holds abilities an effect gave a player
/// (`grant_player_abilities`).
pub(super) fn holder_of_player_abilities(s: &GameState, id: ObjectId) -> bool {
    s.continuous_effects
        .iter()
        .any(|e| e.kind == ContinuousEffectKind::PlayerAbilities { holder: id })
}

/// Rule 611.2a: the abilities an effect gave a player that `holder` stands
/// for end early ("the next time ..." has come). Anything else isn't touched.
pub(crate) fn end_granted_player_abilities(s: &mut GameState, holder: ObjectId) {
    end_effects_where(s, |e| {
        e.kind == ContinuousEffectKind::PlayerAbilities { holder }
    });
}
