use crate::ids::INITIATES_COMPANION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Initiate's Companion: Whenever this creature deals combat damage to a player, untap target creature or land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INITIATES_COMPANION, "Initiate's Companion", "{1}{G}", &["Cat"], 3, 1).with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]))],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("Whenever this creature deals combat damage to a player, untap target creature or land."),
    )
}
