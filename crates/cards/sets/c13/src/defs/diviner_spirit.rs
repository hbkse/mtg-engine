use crate::ids::DIVINER_SPIRIT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Diviner Spirit: Whenever this creature deals combat damage to a player, you and that player each draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DIVINER_SPIRIT, "Diviner Spirit", "{4}{U}", &["Spirit"], 2, 4).with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::EventAmount,
                },
                Effect::DrawCards {
                    player: PlayerRef::Triggering,
                    count: Amount::EventAmount,
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, you and that player each draw that many cards."),
    )
}
