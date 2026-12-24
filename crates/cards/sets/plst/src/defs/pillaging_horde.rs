use crate::ids::PILLAGING_HORDE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Pillaging Horde: When this creature enters, sacrifice it unless you discard a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PILLAGING_HORDE,
        "Pillaging Horde",
        "{2}{R}{R}",
        &["Human", "Barbarian"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::DiscardAtRandom { count: 1 },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                    ObjectFilter::attached_self(),
                )))),
            },
        )
        .with_text("When this creature enters, sacrifice it unless you discard a card at random."),
    )
}
