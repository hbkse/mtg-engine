use crate::ids::KROVIKAN_FETISH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Krovikan Fetish: Enchant creature
// When this Aura enters, draw a card at the beginning of the next turn's upkeep.
// Enchanted creature gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        KROVIKAN_FETISH,
        "Krovikan Fetish",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            // Rule 603.7: a delayed triggered ability.
            Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1)),
        )
        .with_text(
            "When this Aura enters, draw a card at the beginning of the next turn's upkeep.",
        ),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
