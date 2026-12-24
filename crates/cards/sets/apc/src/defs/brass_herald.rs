use crate::ids::BRASS_HERALD;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Brass Herald: As this creature enters, choose a creature type.
// When this creature enters, reveal the top four cards of your library. Put all creature cards of the chosen type revealed this way into your hand and the rest on the bottom of your library in any order.
// Creatures of the chosen type get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRASS_HERALD, "Brass Herald", "{6}", &["Golem"], 2, 2)
        .also_type(Artifact)
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                // Rule 701.20a: the cards are revealed.
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(4)),
                }),
                // "All creature cards of the chosen type": every match is
                // taken (the minimum is capped at the candidates).
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::card_in_library()
                        .with_type(Creature)
                        .chosen_type(),
                    min: u32::MAX,
                    max: u32::MAX,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                },
            ]))
            .with_text("When this creature enters, reveal the top four cards of your library. Put all creature cards of the chosen type revealed this way into your hand and the rest on the bottom of your library in any order."),
        )
        .with_ability(Ability::anthem(ObjectFilter::creature().chosen_type(), 1, 1))
}
