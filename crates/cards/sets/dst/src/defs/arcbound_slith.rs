use crate::helpers::*;
use crate::ids::ARCBOUND_SLITH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Objects;

// Arcbound Slith: Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
// Modular 1 (This creature enters with a +1/+1 counter on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCBOUND_SLITH, "Arcbound Slith", "{2}", &["Slith"], 0, 0)
.also_type(CardType::Artifact)
.modular(1)
.with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text("Whenever this creature deals combat damage to a player, put a +1/+1 counter on it."),
    )
}
