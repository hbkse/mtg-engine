use crate::helpers::*;
use crate::ids::WARTEYE_WITCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Warteye Witch: Whenever this creature or another creature you control dies, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARTEYE_WITCH,
        "Warteye Witch",
        "{2}{B}",
        &["Goblin", "Shaman"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent()
                    .any_of(vec![ObjectFilter::attached_self(), creatures_you_control()]),
            ),
            vec![],
            Effect::scry(1),
        )
        .with_text("Whenever this creature or another creature you control dies, scry 1."),
    )
}
