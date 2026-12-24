use crate::ids::RANGER_OF_EOS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Ranger of Eos: When this creature enters, you may search your library for up to two creature cards with mana value 1 or less, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RANGER_OF_EOS,
        "Ranger of Eos",
        "{3}{W}",
        &["Human", "Soldier", "Ranger"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .max_mana_value(1),
                    max: Amount::Fixed(2),
                    together: vec![],
                    destination: CardDestination::Hand,
                }),
            },
        )
        .with_text("When this creature enters, you may search your library for up to two creature cards with mana value 1 or less, reveal them, put them into your hand, then shuffle."),
    )
}
