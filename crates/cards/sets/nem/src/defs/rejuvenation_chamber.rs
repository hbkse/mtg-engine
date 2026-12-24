use crate::ids::REJUVENATION_CHAMBER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rejuvenation Chamber: Fading 2 (This artifact enters with two fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
// {T}: You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(REJUVENATION_CHAMBER, "Rejuvenation Chamber", "{3}")
        .fading(2)
        .with_ability(
            Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(2))
                .with_text("{T}: You gain 2 life."),
        )
}
