use crate::ids::PHALANX_VANGUARD;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Phalanx Vanguard: Vigilance
// Whenever an artifact you control enters, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHALANX_VANGUARD,
        "Phalanx Vanguard",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![],
            Effect::pump_self(1, 0),
        )
        .with_text(
            "Whenever an artifact you control enters, this creature gets +1/+0 until end of turn.",
        ),
    )
}
