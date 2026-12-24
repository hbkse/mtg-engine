use crate::helpers::*;
use crate::ids::QUINTORIUS_FIELD_HISTORIAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Quintorius, Field Historian: Spirits you control get +1/+0.
// Whenever one or more cards leave your graveyard, create a 3/2 red and white Spirit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUINTORIUS_FIELD_HISTORIAN, "Quintorius, Field Historian", "{3}{R}{W}", &["Elephant", "Cleric"], 2, 4)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::permanent().subtype("Spirit").you_control(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(
            Ability::triggered(
                cards_leave_your_graveyard(),
                vec![],
                Effect::create_tokens(token("stx", token_ids::SPIRIT_3_2_WHITE_RED), 1),
            )
            .with_text("Whenever one or more cards leave your graveyard, create a 3/2 red and white Spirit creature token."),
        )
}
