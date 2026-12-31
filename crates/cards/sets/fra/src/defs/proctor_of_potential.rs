use crate::helpers::*;
use crate::ids::PROCTOR_OF_POTENTIAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Proctor of Potential: Whenever this creature or another creature you control enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.) {W}{U}: Return this card from your graveyard to the battlefield with a finality counter on it. Activate only if you've scried or surveilled this turn. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PROCTOR_OF_POTENTIAL, "Proctor of Potential", "{W}{U}", &["Human", "Cleric"], 3, 1)
        .with_ability(
            Ability::triggered(
                Trigger::enters(this_or(creatures_you_control())),
                vec![],
                Effect::surveil(1),
            )
            .with_text("Whenever this creature or another creature you control enters, surveil 1."),
        )
        .with_ability(graveyard_ability(
            vec![mana("{W}{U}")],
            return_with_finality_counter(),
            Some(scried_or_surveilled()),
            "{W}{U}: Return this card from your graveyard to the battlefield with a finality counter on it. Activate only if you've scried or surveilled this turn.",
        ))
}
