use crate::ids::LOST_IN_THE_WOODS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lost in the Woods: Whenever a creature attacks you or a planeswalker you control, reveal the top card of your library. If it's a Forest card, remove that creature from combat. Then put the revealed card on the bottom of your library.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::enchantment(LOST_IN_THE_WOODS, "Lost in the Woods", "{3}{G}{G}").with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().attacking_you_or_your_planeswalker()),
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::when(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().subtype("Forest"),
                    },
                    Effect::RemoveFromCombat(Objects::Triggering),
                ),
                Effect::PutIntoLibrary {
                    what: top(),
                    position: LibraryPosition::Bottom,
                },
            ]),
        )
        .with_text("Whenever a creature attacks you or a planeswalker you control, reveal the top card of your library. If it's a Forest card, remove that creature from combat. Then put the revealed card on the bottom of your library."),
    )
}
