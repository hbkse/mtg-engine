use crate::ids::RAGGED_VEINS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::That;
use mtg_engine_core::target::ObjectFilter;

// Ragged Veins: Flash
// Enchant creature
// Whenever enchanted creature is dealt damage, its controller loses that much life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        RAGGED_VEINS,
        "Ragged Veins",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached()),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::ControllerOf(That::Triggering),
                amount: Amount::EventAmount,
            },
        )
        .with_text(
            "Whenever enchanted creature is dealt damage, its controller loses that much life.",
        ),
    )
}
