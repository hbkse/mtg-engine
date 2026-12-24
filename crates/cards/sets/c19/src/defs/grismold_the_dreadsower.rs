use crate::helpers::{plus_one_counter, token};
use crate::ids::GRISMOLD_THE_DREADSOWER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Grismold, the Dreadsower: Trample
// At the beginning of your end step, each player creates a 1/1 green Plant creature token.
// Whenever a creature token dies, put a +1/+1 counter on Grismold.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRISMOLD_THE_DREADSOWER,
        "Grismold, the Dreadsower",
        "{1}{B}{G}",
        &["Troll", "Shaman"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::EachPlayer,
                token("c19", token_ids::PLANT_1_1_GREEN),
                Amount::Fixed(1),
            ),
        )
        .with_text("At the beginning of your end step, each player creates a 1/1 green Plant creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().token(true)),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever a creature token dies, put a +1/+1 counter on Grismold."),
    )
}
