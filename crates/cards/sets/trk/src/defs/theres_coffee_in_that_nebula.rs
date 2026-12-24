use crate::helpers::*;
use crate::ids::THERES_COFFEE_IN_THAT_NEBULA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// There's Coffee in that Nebula: Look at the top five cards of your library. You may reveal a Plains card or nonland permanent card with mana value 3 or less from among them and put it into your hand. Put the rest on the bottom in a random order.
// Beam me up {2}{W} (You may cast this card from your graveyard for {2}{W} if you also return a creature you control to its owner's hand. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        THERES_COFFEE_IN_THAT_NEBULA,
        "There's Coffee in that Nebula",
        "{1}{W}",
    )
    .spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(5),
            filter: ObjectFilter::card_in_library().any_of(vec![
                ObjectFilter::card_in_library().subtype("Plains"),
                permanent_card(mtg_engine_core::target::FilterZone::Library)
                    .not_type(CardType::Land)
                    .max_mana_value(3),
            ]),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        },
    )
    .with_ability(Ability::beam_me_up("{2}{W}"))
}
