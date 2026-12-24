use crate::helpers::*;
use crate::ids::CITY_OF_DEATH;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// City of Death: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after VI.)
// I — Create a Treasure token.
// II, III, IV, V, VI — Create a token that's a copy of target non-Saga token you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(CITY_OF_DEATH, "City of Death", "{2}{G}")
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::create_tokens(token("who", token_ids::TREASURE), 1),
        )
        .with_text("I — Create a Treasure token."),
    )
    .with_ability(
        Ability::chapter(
            &[2, 3, 4, 5, 6],
            vec![TargetSpec::object(
                ObjectFilter::permanent().token(true).not_subtype("Saga").you_control(),
            )],
            token_copy(Objects::Target(0), Default::default()),
        )
        .with_text("II, III, IV, V, VI — Create a token that's a copy of target non-Saga token you control."),
    )
}
