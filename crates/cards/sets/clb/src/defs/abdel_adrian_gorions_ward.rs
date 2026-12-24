use crate::helpers::*;
use crate::ids::ABDEL_ADRIAN_GORIONS_WARD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Abdel Adrian, Gorion's Ward: When Abdel Adrian enters, exile any number of other nonland permanents you control until Abdel Adrian leaves the battlefield. Create a 1/1 white Soldier creature token for each permanent exiled this way.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABDEL_ADRIAN_GORIONS_WARD,
        "Abdel Adrian, Gorion's Ward",
        "{4}{W}",
        &["Human", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::ChooseABackground])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_any_number(
                PlayerRef::Controller,
                nonland_permanent().you_control().other(),
            )
            .named("chosen"),
            // Rule 610.3a: nothing is exiled once Abdel Adrian has left.
            Effect::Exile {
                what: Objects::named("chosen"),
                until_source_leaves: true,
            }
            .named("exiled"),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("clb", token_ids::SOLDIER_1_1_WHITE),
                Amount::named("exiled"),
            ),
        ]))
        .with_text("When Abdel Adrian enters, exile any number of other nonland permanents you control until Abdel Adrian leaves the battlefield. Create a 1/1 white Soldier creature token for each permanent exiled this way."),
    )
}
