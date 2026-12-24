use crate::helpers::*;
use crate::ids::LIGHTNING_SURGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lightning Surge: Lightning Surge deals 4 damage to any target.
// Threshold — If there are seven or more cards in your graveyard, instead Lightning Surge deals 6 damage to that permanent or player and the damage can't be prevented.
// Flashback {5}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LIGHTNING_SURGE, "Lightning Surge", "{3}{R}{R}")
        .spell(
            vec![TargetSpec::any_target()],
            Effect::if_else(
                threshold(),
                Effect::seq(vec![
                    // Rule 615.12.
                    Effect::damage_by_cant_be_prevented(Objects::This),
                    Effect::damage(6, 0),
                ]),
                Effect::damage(4, 0),
            ),
        )
        .with_ability(Ability::flashback("{5}{R}{R}"))
}
