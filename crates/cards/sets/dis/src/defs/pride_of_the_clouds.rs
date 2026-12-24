use crate::helpers::*;
use crate::ids::PRIDE_OF_THE_CLOUDS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Pride of the Clouds: Flying
// This creature gets +1/+1 for each other creature on the battlefield with flying.
// Forecast — {2}{W}{U}, Reveal this creature from your hand: Create a 1/1 white and blue Bird creature token with flying. (Activate only during your upkeep and only once each turn.)
pub fn card() -> CardDefinition {
    let fliers = || {
        count(
            ObjectFilter::creature()
                .other()
                .with_keyword(Keyword::Flying),
        )
    };
    CardDefinition::creature(
        PRIDE_OF_THE_CLOUDS,
        "Pride of the Clouds",
        "{W}{U}",
        &["Elemental", "Cat"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: fliers(),
        toughness: fliers(),
    }))
    .with_ability(Ability::forecast(
        vec![mana("{2}{W}{U}")],
        vec![],
        Effect::create_tokens(token("gk2", token_ids::BIRD_1_1_WHITE_BLUE), 1),
        "Forecast — {2}{W}{U}, Reveal this creature from your hand: Create a 1/1 white and blue Bird creature token with flying. (Activate only during your upkeep and only once each turn.)",
    ))
}
