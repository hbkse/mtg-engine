use crate::ids::SCOUT_THE_BORDERS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scout the Borders: Reveal the top five cards of your library. You may put a creature or land card from among them into your hand. Put the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCOUT_THE_BORDERS, "Scout the Borders", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(5)),
            }),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Creature, CardType::Land]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        ]),
    )
}
