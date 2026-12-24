use crate::helpers::*;
use crate::ids::RISHADAN_CUTPURSE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Rishadan Cutpurse: When this creature enters, each opponent sacrifices a permanent of their choice unless they pay {1}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RISHADAN_CUTPURSE, "Rishadan Cutpurse", "{2}{U}", &["Human", "Pirate"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::EachOpponent,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::PlayerSacrifices {
                        player: PlayerRef::EachOpponent,
                        filter: ObjectFilter::permanent(),
                        count: Amount::Fixed(1),
                    })),
                },
            )
            .with_text("When this creature enters, each opponent sacrifices a permanent of their choice unless they pay {1}."),
        )
}
