use crate::helpers::*;
use crate::ids::GLEANCRAWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Gleancrawler: ({B/G} can be paid with either {B} or {G}.)
// Trample
// At the beginning of your end step, return to your hand all creature cards in your graveyard that were put there from the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLEANCRAWLER,
        "Gleancrawler",
        "{3}{B/G}{B/G}{B/G}",
        &["Insect", "Horror"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::ReturnToHand(Objects::Matching(
                creature_card_in_your_graveyard().put_into_graveyard_from_battlefield_this_turn(),
            )),
        )
        .with_text("At the beginning of your end step, return to your hand all creature cards in your graveyard that were put there from the battlefield this turn."),
    )
}
