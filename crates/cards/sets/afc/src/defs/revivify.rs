use crate::helpers::*;
use crate::ids::REVIVIFY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Revivify: Roll a d20 and add the number of creature cards in your graveyard that were put there from the battlefield this turn.
// 1—14 | Return all creature cards in your graveyard that were put there from the battlefield this turn to your hand.
// 15+ | Return those cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    let died_this_turn =
        || creature_card_in_your_graveyard().put_into_graveyard_from_battlefield_this_turn();
    CardDefinition::instant(REVIVIFY, "Revivify", "{2}{W}").spell(
        vec![],
        // Rules 706.2 / 706.3a.
        Effect::roll_die(
            20,
            vec![
                (
                    1,
                    14,
                    Effect::ReturnToHand(Objects::Matching(died_this_turn())),
                ),
                (
                    15,
                    i32::MAX,
                    Effect::put_onto_battlefield(Objects::Matching(died_this_turn())),
                ),
            ],
        )
        .die_modifier(count(died_this_turn())),
    )
}
