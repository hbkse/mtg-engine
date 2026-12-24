use crate::helpers::*;
use crate::ids::GRIFFIN_GUIDE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Griffin Guide: Enchant creature
// Enchanted creature gets +2/+2 and has flying.
// When enchanted creature dies, create a 2/2 white Griffin creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GRIFFIN_GUIDE,
        "Griffin Guide",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::create_tokens(token("tsp", token_ids::GRIFFIN), 1),
        )
        .with_text(
            "When enchanted creature dies, create a 2/2 white Griffin creature token with flying.",
        ),
    )
}
