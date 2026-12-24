use crate::helpers::*;
use crate::ids::THUNDERHAWK_GUNSHIP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Thunderhawk Gunship: Flying
// When this Vehicle enters, create two 2/2 white Astartes Warrior creature tokens with vigilance.
// Whenever this Vehicle attacks, attacking creatures you control gain flying until end of turn.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THUNDERHAWK_GUNSHIP, "Thunderhawk Gunship", "{6}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("40k", token_ids::ASTARTES_WARRIOR_2_2_WHITE), 2),
            )
            .with_text("When this Vehicle enters, create two 2/2 white Astartes Warrior creature tokens with vigilance."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control().attacking()),
                    Keyword::Flying,
                ),
            )
            .with_text("Whenever this Vehicle attacks, attacking creatures you control gain flying until end of turn."),
        )
        .with_ability(Ability::crew(2))
}
