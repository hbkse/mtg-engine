use crate::helpers::*;
use crate::ids::BOTTLE_CAP_BLAST;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Bottle-Cap Blast: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Bottle-Cap Blast deals 5 damage to any target. If excess damage was dealt to a permanent this way, create that many tapped Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOTTLE_CAP_BLAST, "Bottle-Cap Blast", "{4}{R}")
        .with_ability(Ability::improvise())
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::damage(5, 0).named("damaged"),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("pip", token_ids::TREASURE),
                    Amount::excess_named("damaged"),
                )
                .tapped(),
            ]),
        )
}
