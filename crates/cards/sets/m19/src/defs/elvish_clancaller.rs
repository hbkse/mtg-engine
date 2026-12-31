use crate::helpers::*;
use crate::ids::ELVISH_CLANCALLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Elvish Clancaller: Other Elves you control get +1/+1.
// {4}{G}{G}, {T}: Search your library for a card named Elvish Clancaller, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_CLANCALLER,
        "Elvish Clancaller",
        "{G}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().you_control().subtype("Elf").other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}{G}"), Cost::Tap],
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().named("Elvish Clancaller"),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Battlefield,
            },
        )
        .with_text("{4}{G}{G}, {T}: Search your library for a card named Elvish Clancaller, put it onto the battlefield, then shuffle."),
    )
}
