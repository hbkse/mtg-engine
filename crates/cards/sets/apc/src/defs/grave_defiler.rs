use crate::helpers::*;
use crate::ids::GRAVE_DEFILER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Grave Defiler: When this creature enters, reveal the top four cards of your library. Put all Zombie cards revealed this way into your hand and the rest on the bottom of your library in any order.
// {1}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAVE_DEFILER, "Grave Defiler", "{3}{B}", &["Zombie"], 2, 1)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(4)),
                }),
                // "All": the minimum is capped at the candidates.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::card_in_library().subtype("Zombie"),
                    min: u32::MAX,
                    max: u32::MAX,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                },
            ]))
            .with_text("When this creature enters, reveal the top four cards of your library. Put all Zombie cards revealed this way into your hand and the rest on the bottom of your library in any order."),
        )
        .with_ability(
            Ability::activated(vec![mana("{1}{B}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{1}{B}: Regenerate this creature."),
        )
}
