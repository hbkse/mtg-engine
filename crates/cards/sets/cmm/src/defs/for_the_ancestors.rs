use crate::helpers::*;
use crate::ids::FOR_THE_ANCESTORS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// For the Ancestors: Choose a creature type. Look at the top six cards of your library. You may reveal any number of cards of the chosen type from among them and put the revealed cards into your hand. Put the rest on the bottom of your library in a random order.
// Flashback {3}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOR_THE_ANCESTORS, "For the Ancestors", "{2}{G}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseCreatureType,
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    filter: ObjectFilter::card_in_library().chosen_type(),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            ]),
        )
        .with_ability(Ability::flashback("{3}{G}"))
}
