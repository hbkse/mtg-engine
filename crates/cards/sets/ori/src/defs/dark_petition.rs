use crate::helpers::*;
use crate::ids::DARK_PETITION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, ManaProduce, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType::Black;
use mtg_engine_core::target::ObjectFilter;

// Dark Petition: Search your library for a card, put that card into your hand, then shuffle.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, add {B}{B}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DARK_PETITION, "Dark Petition", "{3}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Library,
                filter: ObjectFilter::card_in_library(),
                // Rule 701.23d: a search for just "a card" finds one if
                // the library has any.
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(instant_or_sorcery_in_your_graveyard()),
                    n: 2,
                },
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![Black, Black, Black]),
                    restriction: None,
                    rider: None,
                    persistent: false,
                },
            ),
        ]),
    )
}
