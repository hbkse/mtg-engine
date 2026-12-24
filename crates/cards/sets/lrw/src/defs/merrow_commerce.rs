use crate::ids::MERROW_COMMERCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Merrow Commerce: At the beginning of your end step, untap all Merfolk you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MERROW_COMMERCE, "Merrow Commerce", "{1}{U}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Merfolk"])
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::Untap(Objects::Matching(
                    ObjectFilter::permanent().subtype("Merfolk").you_control(),
                )),
            )
            .with_text("At the beginning of your end step, untap all Merfolk you control."),
        )
}
