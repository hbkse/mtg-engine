//! Cards brought into the game from outside it (rule 400.11).

use crate::engine::asker::Asker;
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;
use crate::zone::Zone;

/// Rule 400.11b: the card `player` owns outside the game at `index` of
/// their sideboard, which they're about to play (an effect allowing it,
/// 601.3 / 305.1): it leaves the sideboard and gets an object, owned and
/// controlled by them, in `Zone::Outside`, from where playing it moves it
/// to the stack (601.2a) or onto the battlefield (305.1) like a card in any
/// other zone. One that isn't played goes back (`return_unplayed_outside`).
pub(crate) fn bring_in_to_play(
    s: &mut GameState,
    player: PlayerId,
    index: usize,
) -> Result<ObjectId, InvalidAction> {
    if index >= s.outside_to_choose(player).len() {
        return Err(InvalidAction::InvalidChoice {
            reason: msg!("errors-no-card-outside-game"),
        });
    }
    let card = s.player_mut(player).sideboard.remove(index);
    Ok(s.new_object(card, player, Zone::Outside(player)))
}

/// Rule 400.11b: brings in (`bring_in_to_play`) every card `player` owns
/// outside the game matching `filter` (judged by its characteristics,
/// 400.11c, with `source` as "this"), to be played as an effect resolves
/// ("cast any number of [filter] spells from among cards you own outside
/// the game", 608.2g); in sideboard order.
pub(crate) fn bring_in_matching(
    s: &mut GameState,
    filter: &crate::target::ObjectFilter,
    by: Asker,
) -> Vec<ObjectId> {
    let player = by.controller;
    let mut found = vec![];
    let mut index = 0;
    while index < s.outside_to_choose(player).len() {
        let card = &s.player(player).sideboard[index];
        if crate::engine::targets::card_matches(s, filter, card, by) {
            found.extend(bring_in_to_play(s, player, index).ok());
        } else {
            index += 1;
        }
    }
    found
}

/// Rule 400.11: a card brought in to be played from outside the game that
/// wasn't played never came into the game: it goes back to its owner's
/// sideboard. Called after each action; the cards a pending decision
/// still offers ("cast any number of spells from among them", 608.2g, or
/// the spell whose mode an opponent chooses, 700.2e) stay until it's
/// answered.
pub(crate) fn return_unplayed_outside(s: &mut GameState) {
    let offered: Vec<ObjectId> = match &s.pending {
        Some(crate::state::Decision::EffectChoice {
            choice: crate::state::EffectChoice::CastAnyOf { cards, lands, .. },
            ..
        }) => cards.iter().chain(lands).copied().collect(),
        Some(
            crate::state::Decision::ChooseSpellMode { spell, .. }
            | crate::state::Decision::Assist { spell, .. }
            | crate::state::Decision::PayAssisted { spell, .. },
        ) => vec![*spell],
        _ => vec![],
    };
    // Rule 707.13: a copy made there isn't one of the player's cards; it
    // ceases to exist if it isn't cast.
    let unplayed: Vec<ObjectId> = s
        .objects
        .values()
        .filter(|o| matches!(o.zone, Zone::Outside(_)) && !o.is_copy && !offered.contains(&o.id))
        .map(|o| o.id)
        .collect();
    for id in unplayed {
        if let Some(o) = s.objects.remove(&id) {
            s.play_permissions.retain(|p| p.card != id);
            let card = o.original_card.clone().unwrap_or_else(|| o.card.clone());
            s.player_mut(o.owner).sideboard.push((*card).clone());
        }
    }
}
