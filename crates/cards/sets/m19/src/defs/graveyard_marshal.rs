use crate::helpers::*;
use crate::ids::GRAVEYARD_MARSHAL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Graveyard Marshal: {2}{B}, Exile a creature card from your graveyard: Create a tapped 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVEYARD_MARSHAL,
        "Graveyard Marshal",
        "{B}{B}",
        &["Zombie", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::ExileMatching(creature_card_in_your_graveyard()),
            ],
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("m19", token_ids::ZOMBIE_2_2_BLACK)),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("{2}{B}, Exile a creature card from your graveyard: Create a tapped 2/2 black Zombie creature token."),
    )
}
