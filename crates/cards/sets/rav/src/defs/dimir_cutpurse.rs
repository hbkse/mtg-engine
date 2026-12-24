use crate::helpers::*;
use crate::ids::DIMIR_CUTPURSE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dimir Cutpurse: Whenever this creature deals combat damage to a player, that player discards a card and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIMIR_CUTPURSE, "Dimir Cutpurse", "{1}{U}{B}", &["Spirit"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    discard_for(1, PlayerRef::Triggering),
                    Effect::draw(1),
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, that player discards a card and you draw a card."),
        )
}
