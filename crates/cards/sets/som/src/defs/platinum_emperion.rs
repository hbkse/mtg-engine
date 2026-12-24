use crate::ids::PLATINUM_EMPERION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Platinum Emperion: Your life total can't change. (You can't gain or lose life. You can't pay any amount of life except 0.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLATINUM_EMPERION,
        "Platinum Emperion",
        "{8}",
        &["Golem"],
        8,
        8,
    )
    .also_type(mtg_engine_core::card::CardType::Artifact)
    .with_ability(Ability::Static(
        mtg_engine_core::ability::StaticAbility::life_total_cant_change(
            mtg_engine_core::ability::Who::You,
        ),
    ))
}
