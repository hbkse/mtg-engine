use crate::helpers::*;
use crate::ids::AUTARCH_MAMMOTH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Autarch Mammoth: When this creature enters and whenever it attacks while saddled, create a 3/3 green Elephant creature token.
// Saddle 5 (Tap any number of other creatures you control with total power 5 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUTARCH_MAMMOTH,
        "Autarch Mammoth",
        "{4}{G}{G}",
        &["Elephant", "Mount"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            ]),
            vec![],
            Effect::create_tokens(token("dft", token_ids::ELEPHANT_3_3_GREEN), 1),
        )
        .with_text("When this creature enters and whenever it attacks while saddled, create a 3/3 green Elephant creature token."),
    )
    .with_ability(Ability::saddle(5))
}
