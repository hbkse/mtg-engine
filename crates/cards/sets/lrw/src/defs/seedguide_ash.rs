use crate::ids::SEEDGUIDE_ASH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Seedguide Ash: When this creature dies, you may search your library for up to three Forest cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEEDGUIDE_ASH,
        "Seedguide Ash",
        "{4}{G}",
        &["Treefolk", "Druid"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().subtype("Forest"),
                    max: Amount::Fixed(3),
                    together: vec![],
                    destination: CardDestination::BattlefieldTapped,
                }),
            },
        )
        .with_text("When this creature dies, you may search your library for up to three Forest cards, put them onto the battlefield tapped, then shuffle."),
    )
}
