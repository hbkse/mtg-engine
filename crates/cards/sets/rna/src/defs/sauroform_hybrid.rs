use crate::helpers::*;
use crate::ids::SAUROFORM_HYBRID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sauroform Hybrid: {4}{G}{G}: Adapt 4. (If this creature has no +1/+1 counters on it, put four +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAUROFORM_HYBRID,
        "Sauroform Hybrid",
        "{1}{G}",
        &["Human", "Lizard", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{4}{G}{G}")], vec![], Effect::adapt(4))
            .with_text("{4}{G}{G}: Adapt 4."),
    )
}
