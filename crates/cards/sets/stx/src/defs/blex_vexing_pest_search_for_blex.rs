use crate::helpers::*;
use crate::ids::BLEX_VEXING_PEST_SEARCH_FOR_BLEX;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Blex, Vexing Pest: Other Pests, Bats, Insects, Snakes, and Spiders you control get +1/+1.
// When Blex dies, you gain 4 life.
// // Search for Blex: Look at the top five cards of your library. You may put any number of them into your hand and the rest into your graveyard. You lose 3 life for each card you put into your hand this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLEX_VEXING_PEST_SEARCH_FOR_BLEX,
        "Blex, Vexing Pest",
        "{2}{G}",
        &["Pest"],
        3,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::permanent()
            .you_control()
            .subtype("Pest")
            .subtype("Bat")
            .subtype("Insect")
            .subtype("Snake")
            .subtype("Spider")
            .other(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    }))
    .with_ability(
        Ability::when_dies(Effect::gain_life(4)).with_text("When Blex dies, you gain 4 life."),
    )
    .with_modal_back_face(
        CardDefinition::sorcery(
            BLEX_VEXING_PEST_SEARCH_FOR_BLEX,
            "Search for Blex",
            "{2}{B}{B}",
        )
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(5),
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: 5,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                }
                .named("taken"),
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(Box::new(Amount::named("taken")), 3),
                },
            ]),
        ),
    )
}
