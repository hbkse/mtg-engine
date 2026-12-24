use crate::helpers::*;
use crate::ids::CORPSE_COBBLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};

// Corpse Cobble: As an additional cost to cast this spell, sacrifice any number of creatures.
// Create an X/X blue and black Zombie creature token with menace, where X is the total power of the sacrificed creatures.
// Flashback {3}{U}{B} (You may cast this card from your graveyard for its flashback cost and any additional costs. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CORPSE_COBBLE, "Corpse Cobble", "{U}{B}")
        .with_ability(Ability::AdditionalCost(Cost::sacrifice_any_number(
            creatures_you_control(),
            0,
        )))
        .with_ability(Ability::flashback("{3}{U}{B}"))
        .spell(
            vec![],
            Effect::sized_tokens(
                token("mid", token_ids::ZOMBIE_X_X_BLUE_BLACK),
                Amount::Fixed(1),
                Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalPowerAsLastExisted,
                },
            ),
        )
}
