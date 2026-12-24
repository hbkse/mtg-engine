use crate::helpers::*;
use crate::ids::THE_ARKENSTONE_SEEK_THE_HEART;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Creature, Supertype};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// The Arkenstone: Creatures you control get +1/+1.
// At the beginning of your end step, draw a card.
// // Seek the Heart: Search your library for a legendary creature card, reveal it, put it into your hand, then shuffle. (Then exile this card. You may cast the artifact later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_ARKENSTONE_SEEK_THE_HEART, "The Arkenstone", "{5}")
        .legendary()
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
        .with_ability(
            Ability::triggered(Trigger::your_end_step(), vec![], Effect::draw(1))
                .with_text("At the beginning of your end step, draw a card."),
        )
        .with_adventure(
            CardDefinition::sorcery(THE_ARKENSTONE_SEEK_THE_HEART, "Seek the Heart", "{2}{W}")
                .with_subtypes(&["Adventure"])
                .spell(
                    vec![],
                    Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::card_in_library()
                            .with_type(Creature)
                            .supertype(Supertype::Legendary),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::Hand,
                    },
                ),
        )
}
