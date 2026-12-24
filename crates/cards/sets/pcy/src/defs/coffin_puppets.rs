use crate::helpers::*;
use crate::ids::COFFIN_PUPPETS;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Coffin Puppets: Sacrifice two lands: Return this card from your graveyard to the battlefield. Activate only during your upkeep and only if you control a Swamp.
pub fn card() -> CardDefinition {
    // Rules 118.3 / 602.2b: two costs, two different lands.
    let land = || {
        Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(COFFIN_PUPPETS, "Coffin Puppets", "{3}{B}{B}", &["Zombie"], 3, 3)
        .with_ability(graveyard_ability(
            vec![land(), land()],
            Effect::put_onto_battlefield(Objects::This),
            // Rule 602.5b: checked only as it's activated.
            Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
                control_at_least(
                    ObjectFilter::permanent().subtype("Swamp").you_control(),
                    1,
                ),
            ])),
            "Sacrifice two lands: Return this card from your graveyard to the battlefield. Activate only during your upkeep and only if you control a Swamp.",
        ))
}
