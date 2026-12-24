use crate::helpers::*;
use crate::ids::HORIZON_EXPLORER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Horizon Explorer: Lands you control enter untapped.
// Whenever you attack a player, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HORIZON_EXPLORER,
        "Horizon Explorer",
        "{2}{G}",
        &["Insect", "Scout"],
        2,
        4,
    )
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersUntapped {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
    }))
    .with_ability(
        // Rule 508.3e: once for each player attacked.
        Ability::triggered(
            Trigger::AttacksPlayer {
                attacker: Who::You,
                defender: Who::Any,
            },
            vec![],
            Effect::create_tokens(token("eoe", token_ids::LANDER), 1),
        )
        .with_text("Whenever you attack a player, create a Lander token."),
    )
}
