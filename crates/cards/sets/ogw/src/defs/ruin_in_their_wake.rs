use crate::helpers::*;
use crate::ids::RUIN_IN_THEIR_WAKE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ruin in Their Wake: Devoid (This card has no color.)
// Search your library for a basic land card and reveal it. You may put that card onto the battlefield tapped if you control a land named Wastes. Otherwise, put that card into your hand. Then shuffle.
pub fn card() -> CardDefinition {
    let to_hand = || Effect::ReturnToHand(Objects::named("found"));
    let tapped = || Effect::PutOntoBattlefield {
        what: Objects::named("found"),
        owner_controls: false,
        tapped: true,
        counters: vec![],
        under: None,
        attached_to: None,
    };
    CardDefinition::sorcery(RUIN_IN_THEIR_WAKE, "Ruin in Their Wake", "{1}{G}")
        .devoid()
        .spell(
            vec![],
            Effect::seq(vec![
                // The card stays in the library, revealed, until it is put
                // onto the battlefield or into the hand (the search shuffles).
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::basic_land_card_in_library(),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Stay,
                }
                .named("found"),
                // "You may put it onto the battlefield tapped if you control a
                // land named Wastes. Otherwise, put it into your hand": with
                // Wastes the player chooses, and declining puts it in hand.
                Effect::if_else(
                    you_control_one(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .named("Wastes"),
                    ),
                    Effect::ChoiceOf(vec![tapped(), to_hand()]),
                    to_hand(),
                ),
            ]),
        )
}
