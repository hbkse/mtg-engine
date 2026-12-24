use crate::helpers::*;
use crate::ids::DRUID_OF_HORNS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Druid of Horns: Whenever you cast an Aura spell that targets this creature, create a 3/3 green Beast creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRUID_OF_HORNS,
        "Druid of Horns",
        "{3}{G}",
        &["Human", "Druid"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().subtype("Aura").targeting_source(),
            ),
            vec![],
            Effect::create_tokens(token("m19", token_ids::BEAST_3_3_GREEN), 1),
        )
        .with_text("Whenever you cast an Aura spell that targets this creature, create a 3/3 green Beast creature token."),
    )
}
