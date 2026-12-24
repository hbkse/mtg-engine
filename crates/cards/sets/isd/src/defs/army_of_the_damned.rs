use crate::ids::ARMY_OF_THE_DAMNED;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Army of the Damned: Create thirteen tapped 2/2 black Zombie creature tokens.
// Flashback {7}{B}{B}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARMY_OF_THE_DAMNED, "Army of the Damned", "{5}{B}{B}{B}")
        .with_ability(Ability::flashback("{7}{B}{B}{B}"))
        .spell(
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(crate::helpers::token("isd", token_ids::ZOMBIE_2_2_BLACK)),
                count: Amount::Fixed(13),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
}
