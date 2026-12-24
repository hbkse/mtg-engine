use crate::ids::SURVIVOR_OF_THE_UNSEEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Survivor of the Unseen: Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// {T}: Draw two cards, then put a card from your hand on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURVIVOR_OF_THE_UNSEEN,
        "Survivor of the Unseen",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::cumulative_upkeep("{2}"))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand().you_control(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::PutIntoLibrary {
                    what: Objects::named("chosen"),
                    position: LibraryPosition::Top,
                },
            ]),
        )
        .with_text("{T}: Draw two cards, then put a card from your hand on top of your library."),
    )
}
