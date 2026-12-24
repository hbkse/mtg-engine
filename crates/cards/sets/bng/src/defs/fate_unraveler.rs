use crate::ids::FATE_UNRAVELER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Fate Unraveler: Whenever an opponent draws a card, this creature deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FATE_UNRAVELER, "Fate Unraveler", "{3}{B}", &["Hag"], 3, 4)
        .also_type(CardType::Enchantment)
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::Opponent, None),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text(
                "Whenever an opponent draws a card, this creature deals 1 damage to that player.",
            ),
        )
}
