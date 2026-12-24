use crate::ids::CONJURERS_MANTLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Conjurer's Mantle: Equipped creature gets +1/+1 and has vigilance.
// Whenever equipped creature attacks, look at the top six cards of your library. You may reveal a card that shares a creature type with that creature from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONJURERS_MANTLE, "Conjurer's Mantle", "{1}{W}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    // Rule 608.2h: as it last existed, if it has left.
                    filter: ObjectFilter::card_in_library().shares(
                        SharedQuality::CreatureType,
                        ObjectFilter::in_zone(FilterZone::Any).among(Objects::Triggering),
                    ),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("Whenever equipped creature attacks, look at the top six cards of your library. You may reveal a card that shares a creature type with that creature from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
        .with_ability(Ability::equip("{1}"))
}
