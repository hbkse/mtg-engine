use crate::helpers::*;
use crate::ids::SEEDSHIP_IMPACT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Seedship Impact: Destroy target artifact or enchantment. If its mana value was 2 or less, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
pub fn card() -> CardDefinition {
    let destroy = || Effect::Destroy(Objects::Target(0));
    CardDefinition::instant(SEEDSHIP_IMPACT, "Seedship Impact", "{1}{G}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        // Its mana value is judged as it was on the battlefield (rule 608.2h).
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(FilterZone::Any).max_mana_value(2),
            },
            Effect::seq(vec![
                destroy(),
                Effect::create_tokens(token("eoe", token_ids::LANDER), 1),
            ]),
            destroy(),
        ),
    )
}
