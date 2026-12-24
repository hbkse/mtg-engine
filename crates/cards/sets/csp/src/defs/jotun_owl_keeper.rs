use crate::helpers::*;
use crate::ids::JOTUN_OWL_KEEPER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Jötun Owl Keeper: Cumulative upkeep {W} or {U} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// When this creature dies, create a 1/1 white Bird creature token with flying for each age counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOTUN_OWL_KEEPER,
        "Jötun Owl Keeper",
        "{2}{W}",
        &["Giant"],
        3,
        3,
    )
    .with_ability(Ability::cumulative_upkeep("{W/U}"))
    // Rule 608.2h: the age counters it had as it last existed.
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("csp", token_ids::BIRD_1_1_WHITE),
                Amount::age_counters(),
            ),
        )
        .with_text("When this creature dies, create a 1/1 white Bird creature token with flying for each age counter on it."),
    )
}
