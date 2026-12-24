use crate::helpers::*;
use crate::ids::SHORELINE_SALVAGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shoreline Salvager: Whenever this creature deals combat damage to a player, if you control an Island, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHORELINE_SALVAGER,
        "Shoreline Salvager",
        "{3}{B}",
        &["Surrakar"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_deals_combat_damage_to_player(),
            you_control_one(ObjectFilter::permanent().subtype("Island")),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, if you control an Island, you may draw a card."),
    )
}
