use crate::ids::THREATS_AROUND_EVERY_CORNER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Threats Around Every Corner: When this enchantment enters, manifest dread.
// Whenever a face-down permanent you control enters, search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        THREATS_AROUND_EVERY_CORNER,
        "Threats Around Every Corner",
        "{3}{G}",
    )
    .with_ability(
        Ability::when_enters(Effect::manifest_dread())
            .with_text("When this enchantment enters, manifest dread."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().face_down(true).you_control()),
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
            },
        )
        .with_text("Whenever a face-down permanent you control enters, search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
