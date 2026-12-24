use crate::helpers::*;
use crate::ids::MOONBLADE_SHINOBI;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Moonblade Shinobi: Ninjutsu {2}{U} ({2}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever this creature deals combat damage to a player, create a 1/1 blue Illusion creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOONBLADE_SHINOBI, "Moonblade Shinobi", "{3}{U}", &["Human", "Ninja"], 3, 2)
        .with_ability(Ability::ninjutsu("{2}{U}"))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::create_tokens(token("mh1", token_ids::ILLUSION_1_1_BLUE_FLYING), 1),
            )
            .with_text("Whenever this creature deals combat damage to a player, create a 1/1 blue Illusion creature token with flying."),
        )
}
