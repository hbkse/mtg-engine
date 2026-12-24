use crate::helpers::*;
use crate::ids::DEATHMARK_PRELATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deathmark Prelate: {2}{B}, {T}, Sacrifice a Zombie: Destroy target non-Zombie creature. It can't be regenerated. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHMARK_PRELATE,
        "Deathmark Prelate",
        "{3}{B}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}{B}"), Cost::Tap, sacrifice_a("Zombie")],
            vec![TargetSpec::object(
                ObjectFilter::creature().not_subtype("Zombie"),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .with_text("{2}{B}, {T}, Sacrifice a Zombie: Destroy target non-Zombie creature. It can't be regenerated. Activate only as a sorcery."),
    )
}
