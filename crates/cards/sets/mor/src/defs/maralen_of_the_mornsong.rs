use crate::helpers::*;
use crate::ids::MARALEN_OF_THE_MORNSONG;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Maralen of the Mornsong: Players can't draw cards.
// At the beginning of each player's draw step, that player loses 3 life, searches their library for a card, puts it into their hand, then shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARALEN_OF_THE_MORNSONG,
        "Maralen of the Mornsong",
        "{1}{B}{B}",
        &["Elf", "Wizard"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_draw(Who::Any)))
    .with_ability(
        // "That player": the player whose draw step began.
        Ability::triggered(
            Trigger::step_begins(Step::Draw, Who::Any),
            vec![],
            Effect::seq(vec![
                lose(3, PlayerRef::Triggering),
                Effect::ChooseCards {
                    chooser: PlayerRef::Triggering,
                    from: CardSource::Library,
                    filter: ObjectFilter::card_in_library(),
                    // Rule 701.23d: a search for just "a card" finds one if
                    // the library has any.
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            ]),
        )
        .with_text("At the beginning of each player's draw step, that player loses 3 life, searches their library for a card, puts it into their hand, then shuffles."),
    )
}
