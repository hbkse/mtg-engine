use crate::ids::WOOD_ELVES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Wood Elves: When this creature enters, search your library for a Forest card, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOOD_ELVES, "Wood Elves", "{2}{G}", &["Elf", "Scout"], 1, 1)
        .with_ability(
            Ability::when_enters(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().subtype("Forest"),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Battlefield,
            })
            .with_text("When this creature enters, search your library for a Forest card, put that card onto the battlefield, then shuffle."),
        )
}
