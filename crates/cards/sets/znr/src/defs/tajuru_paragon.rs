use crate::ids::TAJURU_PARAGON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Tajuru Paragon: Tajuru Paragon is also a Cleric, Rogue, Warrior, and Wizard.
// Kicker {3}
// When this creature enters, if it was kicked, reveal the top six cards of your library. You may put a card that shares a creature type with it from among them into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TAJURU_PARAGON, "Tajuru Paragon", "{1}{G}", &["Elf"], 3, 2)
        .with_ability(Ability::is_also_creature_types(&[
            "Cleric", "Rogue", "Warrior", "Wizard",
        ]))
        .with_ability(Ability::kicker("{3}"))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::Kicked,
                vec![],
                Effect::seq(vec![
                    Effect::Reveal(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(mtg_engine_core::effect::Amount::Fixed(6)),
                    }),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(6),
                        filter: ObjectFilter::card_in_library().shares(
                            SharedQuality::CreatureType,
                            ObjectFilter::attached_self(),
                        ),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Hand,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        together: vec![],
                    },
                ]),
            )
            .with_text("When this creature enters, if it was kicked, reveal the top six cards of your library. You may put a card that shares a creature type with it from among them into your hand. Put the rest on the bottom of your library in a random order."),
        )
}
