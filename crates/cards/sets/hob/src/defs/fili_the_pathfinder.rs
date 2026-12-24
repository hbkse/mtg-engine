use crate::helpers::*;
use crate::ids::FILI_THE_PATHFINDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Fíli the Pathfinder: Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring story for the rest of the game.)
// As long as you have an enduring story, creatures you control get +1/+1.
// Whenever Fíli or another nontoken Dwarf you control enters, create a 2/2 red Dwarf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FILI_THE_PATHFINDER,
        "Fíli the Pathfinder",
        "{3}{W}",
        &["Dwarf", "Scout"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::storied())
    .with_ability(Ability::as_long_as(
        Condition::YouHaveEnduringStory,
        StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Dwarf").token(false).other(),
            ])),
            vec![],
            Effect::create_tokens(token("hob", token_ids::DWARF_2_2_RED), 1),
        )
        .with_text("Whenever Fíli or another nontoken Dwarf you control enters, create a 2/2 red Dwarf creature token."),
    )
}
