use crate::helpers::*;
use crate::ids::SLAVERING_NULLS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Slavering Nulls: Whenever this creature deals combat damage to a player, if you control a Swamp, you may have that player discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SLAVERING_NULLS, "Slavering Nulls", "{1}{R}", &["Goblin", "Zombie"], 2, 1).with_ability(
        Ability::triggered_if(
            Trigger::this_deals_combat_damage_to_player(),
            you_control_one(ObjectFilter::permanent().subtype("Swamp")),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Discard {
                    player: PlayerRef::Triggering,
                    count: Some(Amount::Fixed(1)),
                }),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, if you control a Swamp, you may have that player discard a card."),
    )
}
