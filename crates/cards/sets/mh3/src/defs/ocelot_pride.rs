use crate::helpers::*;
use crate::ids::OCELOT_PRIDE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ocelot Pride: First strike, lifelink
// Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// At the beginning of your end step, if you gained life this turn, create a 1/1 white Cat creature token. Then if you have the city's blessing, for each token you control that entered this turn, create a token that's a copy of it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OCELOT_PRIDE, "Ocelot Pride", "{W}", &["Cat"], 1, 1)
        .with_keywords(&[Keyword::FirstStrike, Keyword::Lifelink])
        .with_ability(Ability::ascend())
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                gained_life_this_turn(),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("mh3", token_ids::CAT_1_1_WHITE), 1),
                    // Rule 702.131b: that Cat may be the tenth permanent,
                    // and the blessing comes at once (ruling).
                    Effect::when(
                        Condition::citys_blessing(),
                        token_copy(
                            Objects::Matching(
                                ObjectFilter::permanent()
                                    .token(true)
                                    .you_control()
                                    .entered_zone_this_turn(),
                            ),
                            Default::default(),
                        ),
                    ),
                ]),
            )
            .with_text("At the beginning of your end step, if you gained life this turn, create a 1/1 white Cat creature token. Then if you have the city's blessing, for each token you control that entered this turn, create a token that's a copy of it."),
        )
}
