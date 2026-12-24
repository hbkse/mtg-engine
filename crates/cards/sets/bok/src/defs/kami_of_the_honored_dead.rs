use crate::ids::KAMI_OF_THE_HONORED_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Kami of the Honored Dead: Flying
// Whenever this creature is dealt damage, you gain that much life.
// Soulshift 6 (When this creature dies, you may return target Spirit card with mana value 6 or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_THE_HONORED_DEAD,
        "Kami of the Honored Dead",
        "{5}{W}{W}",
        &["Spirit"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::soulshift(6))
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature is dealt damage, you gain that much life."),
    )
}
