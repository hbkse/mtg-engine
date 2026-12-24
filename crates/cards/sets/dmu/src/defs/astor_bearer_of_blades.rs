use crate::helpers::*;
use crate::ids::ASTOR_BEARER_OF_BLADES;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Astor, Bearer of Blades: When Astor enters, look at the top seven cards of your library. You may reveal an Equipment or Vehicle card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// Equipment you control have equip {1}.
// Vehicles you control have crew 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASTOR_BEARER_OF_BLADES,
        "Astor, Bearer of Blades",
        "{2}{R}{W}",
        &["Human", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(7),
                filter: ObjectFilter::card_in_library()
                    .subtype("Equipment")
                    .subtype("Vehicle"),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("When Astor enters, look at the top seven cards of your library. You may reveal an Equipment or Vehicle card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Equipment").you_control(),
        ability: Box::new(Ability::Equip(cost("{1}"))),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Vehicle").you_control(),
        ability: Box::new(Ability::crew(1)),
    }))
}
