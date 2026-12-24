use crate::helpers::*;
use crate::ids::COMMANDO_RAID;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Commando Raid: Until end of turn, target creature you control gains "When this creature deals combat damage to a player, you may have it deal damage equal to its power to target creature that player controls."
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMMANDO_RAID, "Commando Raid", "{2}{R}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::gain_ability(
            Objects::Target(0),
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![creature_that_player_controls()],
                may(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                }),
            )
            .with_text("When this creature deals combat damage to a player, you may have it deal damage equal to its power to target creature that player controls."),
        ),
    )
}
