use crate::helpers::delirium;
use crate::ids::PROPHETIC_TITAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Prophetic Titan: Delirium — When this creature enters, choose one. If there are four or more card types among cards in your graveyard, choose both instead.
// • This creature deals 4 damage to any target.
// • Look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PROPHETIC_TITAN, "Prophetic Titan", "{4}{U}{R}", &["Giant", "Wizard"], 4, 4)
        .with_ability(
            Ability::triggered_modal(
                Trigger::this_enters(),
                None,
                vec![
                    (vec![TargetSpec::any_target()], Effect::damage(4, 0)),
                    (
                        vec![],
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::TopOfLibrary(4),
                            filter: ObjectFilter::card_in_library(),
                            min: 1,
                            max: 1,
                            destination: CardDestination::Hand,
                            rest: RestDestination::BottomOfLibraryRandomOrder,
                            together: vec![],
                        },
                    ),
                ],
                false,
            )
            // Rules 700.2d / 603.3c: delirium is checked as the ability is
            // put on the stack, and not again.
            .choosing_amount(Amount::IfElse {
                condition: Box::new(delirium()),
                then: Box::new(Amount::Fixed(2)),
                otherwise: Box::new(Amount::Fixed(1)),
            })
            .with_text("Delirium — When this creature enters, choose one. If there are four or more card types among cards in your graveyard, choose both instead.\n• This creature deals 4 damage to any target.\n• Look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your library in a random order."),
        )
}
