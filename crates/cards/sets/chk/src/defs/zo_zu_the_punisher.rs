use crate::ids::ZO_ZU_THE_PUNISHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Land;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::That;
use mtg_engine_core::target::ObjectFilter;

// Zo-Zu the Punisher: Whenever a land enters, Zo-Zu deals 2 damage to that land's controller.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZO_ZU_THE_PUNISHER,
        "Zo-Zu the Punisher",
        "{1}{R}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().with_type(Land)),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever a land enters, Zo-Zu deals 2 damage to that land's controller."),
    )
}
