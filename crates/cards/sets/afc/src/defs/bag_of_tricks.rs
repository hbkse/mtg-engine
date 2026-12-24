use crate::helpers::*;
use crate::ids::BAG_OF_TRICKS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bag of Tricks: {4}{G}, {T}: Roll a d8. Reveal cards from the top of your library until you reveal a creature card with mana value equal to the result. Put that card onto the battlefield and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BAG_OF_TRICKS, "Bag of Tricks", "{1}{G}").with_ability(
        Ability::activated(
            vec![mana("{4}{G}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::roll_die(8, vec![]).named("result"),
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .mana_value_amount(Amount::named("result")),
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: None,
                    choose: None,
                },
            ]),
        )
        .with_text("{4}{G}, {T}: Roll a d8. Reveal cards from the top of your library until you reveal a creature card with mana value equal to the result. Put that card onto the battlefield and the rest on the bottom of your library in a random order."),
    )
}
