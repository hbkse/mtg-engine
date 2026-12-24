use crate::ids::CARAVAN_VIGIL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Caravan Vigil: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// Morbid — You may put that card onto the battlefield instead of putting it into your hand if a creature died this turn.
pub fn card() -> CardDefinition {
    let to_hand = || Effect::ReturnToHand(Objects::named("found"));
    CardDefinition::sorcery(CARAVAN_VIGIL, "Caravan Vigil", "{G}").spell(
        vec![],
        Effect::seq(vec![
            // The card stays in the library, revealed, until it is put into
            // the hand or onto the battlefield (the search shuffles).
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Stay,
            }
            .named("found"),
            Effect::if_else(
                Condition::creature_died_this_turn(),
                Effect::ChoiceOf(vec![
                    Effect::put_onto_battlefield(Objects::named("found")),
                    to_hand(),
                ]),
                to_hand(),
            ),
        ]),
    )
}
