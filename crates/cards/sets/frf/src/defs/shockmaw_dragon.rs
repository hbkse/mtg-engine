use crate::helpers::*;
use crate::ids::SHOCKMAW_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Shockmaw Dragon: Flying
// Whenever this creature deals combat damage to a player, it deals 1 damage to each creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHOCKMAW_DRAGON, "Shockmaw Dragon", "{4}{R}{R}", &["Dragon"], 4, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(opponents_creatures()),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, it deals 1 damage to each creature that player controls."),
    )
}
