//! "Note the mana value of each card as it's put into exile. [This
//! creature]'s power is equal to the greatest number noted for it this turn."
//!
//! Only a permanent notes, and only while it has the ability (rules 113.6,
//! 702.26b: not one that's phased out), as each card is put into exile. The
//! mana value is the card's in exile (rule 202.3: {X} is 0; a face-down card
//! has mana value 0), and stays noted wherever the card goes. A new object
//! has nothing noted (rule 400.7).

use crate::ability::StaticAbility;
use crate::event::GameEvent;
use crate::ids::ObjectId;
use crate::state::GameState;
use crate::zone::Zone;

/// The permanents that note mana values note that of the card `event` put
/// into exile, if it did (tokens aren't cards, rule 111.6).
pub(crate) fn note(s: &mut GameState, event: &GameEvent) {
    let GameEvent::ZoneChange {
        object,
        to: Zone::Exile,
        ..
    } = event
    else {
        return;
    };
    let notes = |st: &StaticAbility| *st == StaticAbility::NotesManaValuesOfExiledCards;
    if !s.could_have_static(notes) || s.object(*object).is_none_or(|o| o.card.is_token) {
        return;
    }
    let (mana_value, noting): (u32, Vec<ObjectId>) = {
        let _layers = s.layer_session();
        (
            s.characteristics_arc(*object).map_or(0, |c| c.mana_value()),
            s.static_sources()
                .filter(|o| o.is_on_battlefield() && s.active_statics(o).iter().any(notes))
                .map(|o| o.id)
                .collect(),
        )
    };
    let turn = s.turn.number;
    for id in noting {
        let before = greatest_this_turn(s, id);
        if let Some(o) = s.object_mut(id) {
            o.greatest_noted = Some((turn, before.max(mana_value)));
        }
    }
}

/// The greatest number noted for the permanent `id` this turn, else 0.
pub(crate) fn greatest_this_turn(s: &GameState, id: ObjectId) -> u32 {
    s.object(id)
        .filter(|o| o.is_on_battlefield())
        .and_then(|o| o.greatest_noted)
        .filter(|(turn, _)| *turn == s.turn.number)
        .map_or(0, |(_, greatest)| greatest)
}
