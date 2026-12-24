use crate::helpers::*;
use crate::ids::LUXURIOUS_LOCOMOTIVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Luxurious Locomotive: Whenever this Vehicle attacks, create a Treasure token for each creature that crewed it this turn. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
// Crew 1. Activate only once each turn. (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    let crew = match Ability::crew(1) {
        Ability::Activated(mut a) => {
            a.once_per_turn = true;
            Ability::Activated(a).with_text("Crew 1. Activate only once each turn.")
        }
        other => other,
    };
    CardDefinition::artifact(LUXURIOUS_LOCOMOTIVE, "Luxurious Locomotive", "{5}")
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 5)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("otj", token_ids::TREASURE)),
                    // Rule 702.122c: those gone since included (ruling).
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::CreaturesThatCrewedIt,
                    },
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("Whenever this Vehicle attacks, create a Treasure token for each creature that crewed it this turn. (They're artifacts with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
        )
        .with_ability(crew)
}
