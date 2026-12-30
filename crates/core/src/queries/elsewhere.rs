//! The cards a player can use now that are neither in their hand nor on the
//! battlefield: those they can play from another player's hand, a graveyard,
//! exile, the command zone or the top of a library (rules 305.1, 601.3),
//! those with an ability they can activate there (602.1, 113.6b), and those
//! they can plot from there (702.170f). Each says in a word or
//! two what lets it be used from there, for a client that shows it with
//! their hand ("Flashback", "From exile"). And those cards whether or not
//! they can be used at this moment ([`offered_elsewhere`]).

use super::casting::Way;
use super::playable::{PlayableCard, candidates, castable, playable_land};
use crate::ability::{Ability, Keyword};
use crate::action::{AlternativeCost, ApplyFlags, GameAction};
use crate::card::SplitHalf;
use crate::i18n::tr;
use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;
use crate::state::GameState;
use crate::zone::Zone;
use serde::{Deserialize, Serialize};

/// One card [`usable_elsewhere`] lists.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct UsableElsewhere {
    pub object: ObjectId,
    /// The zone it's in and is used from.
    pub zone: Zone,
    /// What lets it be used from there: the keyword or designation that
    /// does ("Flashback", "Escape", "Embalm", "Plotted"), or else where it
    /// is ("From graveyard", "From exile").
    pub label: String,
}

/// Every card outside `player`'s hand and the battlefield that they can
/// play, plot, or activate an ability of, right now; in zone order: other
/// players' hands, graveyards, exile, the command zone, tops of libraries.
pub fn usable_elsewhere(state: &GameState, player: PlayerId) -> Vec<UsableElsewhere> {
    let _layers = state.layer_session();
    candidates(state, player)
        .into_iter()
        .filter(|(_, zone)| *zone != Zone::Hand(player))
        .filter_map(|(object, zone)| {
            let obj = state.object(object)?;
            let mut played = playable_land(state, player, object, zone);
            played.extend(castable(state, player, object, zone));
            let used = !played.is_empty();
            let keyword = played
                .iter()
                .find_map(|p| playing_keyword(state, player, obj, p));
            let label = match keyword {
                Some(label) => label,
                None if used => from_zone(zone),
                None => match activated(state, player, object) {
                    Some(keyword) => keyword.unwrap_or_else(|| from_zone(zone)),
                    None if plottable(state, player, object) => tr!("elsewhere-plot"),
                    None => return None,
                },
            };
            Some(UsableElsewhere {
                object,
                zone,
                label,
            })
        })
        .collect()
}

/// One card [`offered_elsewhere`] lists.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct OfferedElsewhere {
    pub object: ObjectId,
    /// The zone it's in and is used from.
    pub zone: Zone,
    /// What lets it be used from there, as in [`UsableElsewhere`].
    pub label: String,
    /// It can be used right now; if not, [`why_not`](super::why_not())
    /// says why.
    pub now: bool,
}

/// Every card outside `player`'s hand and the battlefield that something
/// lets them play, plot, or activate an ability of from where it is: those
/// [`usable_elsewhere`] lists, and those only the mana, the targets, the
/// other costs, the time or a condition is wanting for ("Flashback" on a
/// card with nothing to target). Not one that can't be used from there this
/// turn whatever happens: plotted or foretold this turn, or with mayhem and
/// not discarded this turn. In the same order.
pub fn offered_elsewhere(state: &GameState, player: PlayerId) -> Vec<OfferedElsewhere> {
    if state.pending.is_some() || state.priority != Some(player) {
        return vec![];
    }
    let now = usable_elsewhere(state, player);
    candidates(state, player)
        .into_iter()
        .filter(|(_, zone)| *zone != Zone::Hand(player))
        .filter_map(|(object, zone)| {
            let usable = now.iter().find(|u| u.object == object);
            let label = match usable {
                Some(usable) => usable.label.clone(),
                // Rule 401.2: nothing is said of a card they can't see.
                None if !state.knows(object, player) => return None,
                None => offered(state, player, object, zone)?,
            };
            Some(OfferedElsewhere {
                object,
                zone,
                label,
                now: usable.is_some(),
            })
        })
        .collect()
}

/// What lets `player` use the card from `zone`, though they can't now.
fn offered(state: &GameState, player: PlayerId, id: ObjectId, zone: Zone) -> Option<String> {
    let card = state.object(id)?;
    let ways = super::why_not::ways_let(state, player, id);
    let keyword = ways.iter().find_map(|way| {
        let half = match way.way {
            Way::Half(half) => Some(half),
            _ => None,
        };
        casting_keyword(state, player, card, way.cost, half)
    });
    let land = super::why_not::land_let_from_here(state, player, id);
    if keyword.is_some() {
        return keyword;
    }
    if land {
        return on_adventure(player, card)
            .or_else(|| costless_mayhem(state, player, card))
            .or_else(|| Some(from_zone(zone)));
    }
    if !ways.is_empty() {
        return Some(from_zone(zone));
    }
    let abilities = state.ability_list(id);
    if let Some(first) = super::why_not::abilities_here(state, player, id).first() {
        let keyword = abilities.get(*first).and_then(activated_keyword);
        return Some(keyword.unwrap_or_else(|| from_zone(zone)));
    }
    let plots = !crate::mechanics::plot::plot_costs(state, player, id).is_empty();
    plots.then(|| tr!("elsewhere-plot"))
}

/// Rules 702.170a / 702.170f: whether `player` can plot the card from where
/// it is now, for one of its plot costs.
pub(super) fn plottable(state: &GameState, player: PlayerId, id: ObjectId) -> bool {
    let costs = crate::mechanics::plot::plot_costs(state, player, id);
    (0..costs.len()).any(|ability| {
        let plot = GameAction::plot(player, id).ability(ability).build();
        super::auto_payment(state, &plot)
            .is_ok_and(|paid| crate::apply(state, paid, &ApplyFlags::NONE).is_ok())
    })
}

/// The first ability of the card in this zone that `player` can activate:
/// its keyword, if it's a keyword's; `None` when there's no such ability.
fn activated(state: &GameState, player: PlayerId, id: ObjectId) -> Option<Option<String>> {
    let abilities = state.ability_list(id);
    super::abilities_for(state, id, player, None)
        .iter()
        .filter(|a| {
            matches!(
                a.kind,
                super::AbilityKind::Activated | super::AbilityKind::Mana
            )
        })
        .find(|a| super::can_activate(state, player, id, a.index))
        .map(|a| abilities.get(a.index).and_then(activated_keyword))
}

/// The keyword whose activated form works from a graveyard, by name.
fn activated_keyword(ability: &Ability) -> Option<String> {
    Some(match ability {
        Ability::Embalm(_) => tr!("elsewhere-embalm"),
        Ability::Encore(_) => tr!("elsewhere-encore"),
        Ability::Eternalize { .. } => tr!("elsewhere-eternalize"),
        Ability::Scavenge(_) => tr!("elsewhere-scavenge"),
        Ability::Unearth(_) | Ability::UnearthWith(_) => tr!("elsewhere-unearth"),
        _ => return None,
    })
}

/// The keyword or designation that lets `player` play the card the way
/// `played` does (rule 601.3); `None` when it's an effect that names none.
fn playing_keyword(
    state: &GameState,
    player: PlayerId,
    card: &GameObject,
    played: &PlayableCard,
) -> Option<String> {
    let GameAction::CastSpell { payment, half, .. } = &played.action else {
        // Rule 716.3d: a land that went on an adventure. Rule 702.187c: one
        // with mayhem, discarded this turn.
        return on_adventure(player, card).or_else(|| costless_mayhem(state, player, card));
    };
    casting_keyword(state, player, card, payment.alternative, *half)
}

/// [`playing_keyword`] for casting the card for `alternative` (`None`: its
/// mana cost), or that `half` of it.
fn casting_keyword(
    state: &GameState,
    player: PlayerId,
    card: &GameObject,
    alternative: Option<AlternativeCost>,
    half: Option<SplitHalf>,
) -> Option<String> {
    if let Some(alternative) = alternative {
        // Rule 702.170d.
        if alternative == AlternativeCost::WithoutPayingManaCost {
            return (card.zone == Zone::Exile && card.plotted_turn.is_some())
                .then(|| tr!("elsewhere-plotted"));
        }
        // A keyword that only gives a cost ("evoke") isn't what lets it be
        // cast from here, when it could be cast for its mana cost too.
        return super::casting::only_way_from_here(state, card.id, alternative)
            .then(|| alternative_keyword(alternative))
            .flatten();
    }
    let yours = state.in_graveyard_to_play_from(player, card.zone);
    // Rule 702.127a: the half that's cast from a graveyard.
    let aftermath = half
        .zip(card.card.split.as_deref())
        .is_some_and(|(h, split)| split.half(h).has_printed_keyword(Keyword::Aftermath));
    if yours && aftermath {
        return Some(tr!("elsewhere-aftermath"));
    }
    // Rules 702.133a / 702.81a.
    if yours && crate::mechanics::jump_start::casts_from_graveyard(state, card.id) {
        return Some(tr!("elsewhere-jump-start"));
    }
    if yours && state.ability_list(card.id).contains(&Ability::retrace()) {
        return Some(tr!("elsewhere-retrace"));
    }
    on_adventure(player, card)
        .or_else(|| costless_mayhem(state, player, card))
        .or_else(|| {
            // Rule 723.3c.
            crate::mechanics::prepare::cast_permission(state, player, card.id)
                .map(|_| tr!("elsewhere-prepared"))
        })
}

/// Rule 716.3d: it went on an adventure, so it can be played from exile.
fn on_adventure(player: PlayerId, card: &GameObject) -> Option<String> {
    crate::mechanics::adventure::cast_permission(player, card)
        .map(|_| tr!("elsewhere-on-adventure"))
}

/// Rules 702.187b-c: discarded this turn, with mayhem that has no cost.
fn costless_mayhem(state: &GameState, player: PlayerId, card: &GameObject) -> Option<String> {
    (matches!(card.zone, Zone::Graveyard(_))
        && matches!(
            crate::mechanics::mayhem::cast_permission(
                state,
                player,
                card,
                &crate::action::Payment::default()
            ),
            Ok(Some(_))
        ))
    .then(|| tr!("cast-keyword-mayhem"))
}

/// The keyword an alternative cost is, by name, for those a card may have to
/// be cast for from outside the hand.
fn alternative_keyword(alternative: AlternativeCost) -> Option<String> {
    Some(match alternative {
        AlternativeCost::Flashback => tr!("cast-keyword-flashback"),
        AlternativeCost::Escape => tr!("cast-keyword-escape"),
        AlternativeCost::Disturb => tr!("cast-keyword-disturb"),
        AlternativeCost::Harmonize => tr!("cast-keyword-harmonize"),
        AlternativeCost::Mayhem => tr!("cast-keyword-mayhem"),
        AlternativeCost::BeamMeUp => tr!("cast-keyword-beam-me-up"),
        AlternativeCost::Warp => tr!("cast-keyword-warp"),
        AlternativeCost::Blitz => tr!("cast-keyword-blitz"),
        AlternativeCost::Sneak => tr!("cast-keyword-sneak"),
        AlternativeCost::Airbend => tr!("cast-keyword-airbend"),
        AlternativeCost::Foretell => tr!("cast-keyword-foretell"),
        AlternativeCost::Printed
        | AlternativeCost::WithoutPayingManaCost
        | AlternativeCost::Offered
        | AlternativeCost::Miracle
        | AlternativeCost::Madness
        | AlternativeCost::WebSlinging
        | AlternativeCost::Evoke
        | AlternativeCost::Allowed
        | AlternativeCost::LifeEqualToManaValue
        | AlternativeCost::WaterbendManaValue
        | AlternativeCost::Morph
        | AlternativeCost::Disguise
        | AlternativeCost::Impending
        | AlternativeCost::Bestow
        | AlternativeCost::Mutate
        | AlternativeCost::Emerge
        | AlternativeCost::Freerunning
        | AlternativeCost::Dash
        | AlternativeCost::MoreThanMeetsTheEye
        | AlternativeCost::Cleave
        | AlternativeCost::Overload => return None,
    })
}

fn from_zone(zone: Zone) -> String {
    match zone {
        Zone::Hand(_) => tr!("elsewhere-from-hand"),
        Zone::Graveyard(_) => tr!("elsewhere-from-graveyard"),
        Zone::Exile => tr!("elsewhere-from-exile"),
        Zone::Library(_) => tr!("elsewhere-from-library"),
        Zone::Command => tr!("elsewhere-from-command"),
        _ => String::new(),
    }
}
