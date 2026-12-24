use crate::ids::SIXTH_SENSE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sixth Sense: Enchant creature
// Enchanted creature has "Whenever this creature deals combat damage to a player, you may draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::aura(SIXTH_SENSE, "Sixth Sense", "{G}", ObjectFilter::creature()).with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::this_deals_combat_damage_to_player(),
                    vec![],
                    Effect::Optional {
                        effect: Box::new(Effect::draw(1)),
                    },
                )
                .with_text(
                    "Whenever this creature deals combat damage to a player, you may draw a card.",
                ),
            ),
        }),
    )
}
