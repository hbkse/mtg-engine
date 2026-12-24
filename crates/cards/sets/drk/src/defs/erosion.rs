use crate::helpers::cost;
use crate::ids::EROSION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Erosion: Enchant land
// At the beginning of the upkeep of enchanted land's controller, destroy that land unless that player pays {1} or 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        EROSION,
        "Erosion",
        "{U}{U}{U}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Triggering,
                // Rule 118.12a: "{1} or 1 life", the payer's choice.
                cost: ResolutionCost::OneOf(vec![
                    ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    ResolutionCost::Life {
                        amount: Amount::Fixed(1),
                    },
                ]),
                then: None,
                otherwise: Some(Box::new(Effect::Destroy(Objects::Triggering))),
            },
        )
        .with_text("At the beginning of the upkeep of enchanted land's controller, destroy that land unless that player pays {1} or 1 life."),
    )
}
