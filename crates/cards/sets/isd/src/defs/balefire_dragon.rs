use crate::ids::BALEFIRE_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Balefire Dragon: Flying
// Whenever this creature deals combat damage to a player, it deals that much damage to each creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BALEFIRE_DRAGON, "Balefire Dragon", "{5}{R}{R}", &["Dragon"], 6, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature().triggering_player_controls()),
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, it deals that much damage to each creature that player controls."),
        )
}
