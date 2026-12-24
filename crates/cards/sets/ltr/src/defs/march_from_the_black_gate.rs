use crate::ids::MARCH_FROM_THE_BLACK_GATE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// March from the Black Gate: When this enchantment enters and whenever an Army you control attacks, amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        MARCH_FROM_THE_BLACK_GATE,
        "March from the Black Gate",
        "{1}{B}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::attacks(ObjectFilter::permanent().subtype("Army").you_control()),
            ]),
            vec![],
            Effect::amass_you("Orc", 1),
        )
        .with_text(
            "When this enchantment enters and whenever an Army you control attacks, amass Orcs 1.",
        ),
    )
}
