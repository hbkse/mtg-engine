use crate::ids::SPECTRUM_SENTINEL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Spectrum Sentinel: Protection from multicolored (This creature can't be blocked, targeted, dealt damage, enchanted, or equipped by anything multicolored.)
// Whenever a nonbasic land an opponent controls enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTRUM_SENTINEL,
        "Spectrum Sentinel",
        "{1}",
        &["Soldier"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).multicolored(),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic)
                    .opponent_controls(),
            ),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever a nonbasic land an opponent controls enters, you gain 1 life."),
    )
}
