use crate::helpers::*;
use crate::ids::THORNVAULT_FORAGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Thornvault Forager: {T}: Add {G}.
// {T}, Forage: Add two mana in any combination of colors. (To forage, exile three cards from your graveyard or sacrifice a Food.)
// {3}{G}, {T}: Search your library for a Squirrel card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORNVAULT_FORAGER,
        "Thornvault Forager",
        "{1}{G}",
        &["Squirrel", "Ranger"],
        2,
        2,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_ability(mana_ability(
        vec![Cost::Tap, Cost::Forage],
        Effect::produce(ManaProduce::any_combination(Amount::Fixed(2))),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}"), Cost::Tap],
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().subtype("Squirrel"),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            },
        )
        .with_text("{3}{G}, {T}: Search your library for a Squirrel card, reveal it, put it into your hand, then shuffle."),
    )
}
