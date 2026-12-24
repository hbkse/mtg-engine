use crate::ids::MANDIBLE_JUSTICIAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mandible Justiciar: Lifelink
// Whenever another artifact you control enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MANDIBLE_JUSTICIAR,
        "Mandible Justiciar",
        "{1}{W}",
        &["Phyrexian", "Cleric"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever another artifact you control enters, this creature gets +1/+1 until end of turn."),
    )
}
