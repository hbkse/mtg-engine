use crate::helpers::*;
use crate::ids::ARCANE_INVESTIGATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Arcane Investigator: Search the Room — {5}{U}: Roll a d20.
// 1—9 | Draw a card.
// 10—20 | Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCANE_INVESTIGATOR,
        "Arcane Investigator",
        "{1}{U}",
        &["Elf", "Wizard"],
        2,
        1,
    )
    // Rules 706.1 / 706.3a.
    .with_ability(
        Ability::activated(
            vec![mana("{5}{U}")],
            vec![],
            Effect::roll_die(
                20,
                vec![
                    (1, 9, Effect::draw(1)),
                    (
                        10,
                        20,
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::TopOfLibrary(3),
                            filter: ObjectFilter::card_in_library(),
                            min: 1,
                            max: 1,
                            destination: CardDestination::Hand,
                            rest: RestDestination::BottomOfLibraryAnyOrder,
                            together: vec![],
                        },
                    ),
                ],
            ),
        )
        .with_text("Search the Room — {5}{U}: Roll a d20."),
    )
}
