use crate::helpers::*;
use crate::ids::RANKLE_MASTER_OF_PRANKS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rankle, Master of Pranks: Flying, haste
// Whenever Rankle deals combat damage to a player, choose any number —
// • Each player discards a card.
// • Each player loses 1 life and draws a card.
// • Each player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    let mut ability = Ability::triggered_modal(
        Trigger::this_deals_combat_damage_to_player(),
        None,
        vec![
            (vec![], discard_for(1, PlayerRef::EachPlayer)),
            (
                vec![],
                Effect::seq(vec![
                    Effect::LoseLife {
                        player: PlayerRef::EachPlayer,
                        amount: Amount::Fixed(1),
                    },
                    Effect::DrawCards {
                        player: PlayerRef::EachPlayer,
                        count: Amount::Fixed(1),
                    },
                ]),
            ),
            (
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachPlayer,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            ),
        ],
        false,
    )
    .choosing_up_to();
    if let Ability::Triggered(t) = &mut ability {
        t.choose = 3;
    }
    CardDefinition::creature(
        RANKLE_MASTER_OF_PRANKS,
        "Rankle, Master of Pranks",
        "{2}{B}{B}",
        &["Faerie", "Rogue"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flying, Haste])
    .with_ability(ability.with_text("Whenever Rankle deals combat damage to a player, choose any number —\n• Each player discards a card.\n• Each player loses 1 life and draws a card.\n• Each player sacrifices a creature of their choice."))
}
