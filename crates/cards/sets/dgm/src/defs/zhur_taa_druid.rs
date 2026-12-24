use crate::helpers::*;
use crate::ids::ZHUR_TAA_DRUID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Zhur-Taa Druid: {T}: Add {G}.
// Whenever you tap this creature for mana, it deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZHUR_TAA_DRUID,
        "Zhur-Taa Druid",
        "{R}{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_ability(
        // Rule 605.1b: it adds no mana, so it isn't a mana ability.
        Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::attached_self()),
            vec![],
            each_opponent_damage(1),
        )
        .with_text("Whenever you tap this creature for mana, it deals 1 damage to each opponent."),
    )
}
