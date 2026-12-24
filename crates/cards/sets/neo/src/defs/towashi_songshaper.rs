use crate::ids::TOWASHI_SONGSHAPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Towashi Songshaper: Whenever another artifact you control enters, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOWASHI_SONGSHAPER,
        "Towashi Songshaper",
        "{1}{R}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::pump_self(1, 0),
        )
        .with_text("Whenever another artifact you control enters, this creature gets +1/+0 until end of turn."),
    )
}
