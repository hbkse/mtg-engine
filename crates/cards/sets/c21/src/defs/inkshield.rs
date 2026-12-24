use crate::helpers::*;
use crate::ids::INKSHIELD;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, PlayerRef};
// Inkshield: Prevent all combat damage that would be dealt to you this turn. For each 1 damage prevented this way, create a 2/1 white and black Inkling creature token with flying.
pub fn card() -> CardDefinition {
    // Rule 615.5: the tokens are created right after the damage is prevented.
    CardDefinition::instant(INKSHIELD, "Inkshield", "{3}{W}{B}").spell(
        vec![],
        DamageShield::to(DamageTo::Players(PlayerRef::Controller))
            .combat()
            .then(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("stx", token_ids::INKLING_2_1_WHITE_BLACK),
                Amount::EventAmount,
            ))
            .effect(),
    )
}
