use crate::ids::AZAMI_LADY_OF_SCROLLS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Azami, Lady of Scrolls: Tap an untapped Wizard you control: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZAMI_LADY_OF_SCROLLS,
        "Azami, Lady of Scrolls",
        "{2}{U}{U}{U}",
        &["Human", "Wizard"],
        0,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::permanent()
                    .subtype("Wizard")
                    .you_control()
                    .tapped(false),
                1,
            )],
            vec![],
            Effect::draw(1),
        )
        .with_text("Tap an untapped Wizard you control: Draw a card."),
    )
}
