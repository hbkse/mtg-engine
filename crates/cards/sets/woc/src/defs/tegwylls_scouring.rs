use crate::helpers::*;
use crate::ids::TEGWYLLS_SCOURING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tegwyll's Scouring: You may cast this spell as though it had flash by tapping three untapped creatures you control with flying in addition to paying its other costs.
// Destroy all creatures. Create three 1/1 black Faerie Rogue creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEGWYLLS_SCOURING, "Tegwyll's Scouring", "{4}{B}{B}")
        // Rules 601.3c / 118.8b: an optional additional cost, and with it
        // paid the spell may be cast as though it had flash.
        .with_ability(Ability::OptionalAdditionalCost(Cost::tap_matching(
            creatures_you_control().with_keyword(Keyword::Flying),
            3,
        )))
        .with_ability(Ability::FlashIf(Condition::AdditionalCostPaid))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
                Effect::create_tokens(token("woc", token_ids::FAERIE_ROGUE_1_1_BLACK), 3),
            ]),
        )
}
