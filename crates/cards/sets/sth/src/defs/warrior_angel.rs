use crate::ids::WARRIOR_ANGEL;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Warrior Angel: Flying
// Whenever this creature deals damage, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARRIOR_ANGEL,
        "Warrior Angel",
        "{4}{W}{W}",
        &["Angel", "Warrior"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Anything,
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature deals damage, you gain that much life."),
    )
}
