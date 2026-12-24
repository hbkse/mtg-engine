use crate::ids::BENTHIC_CRIMINOLOGISTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Benthic Criminologists: Whenever this creature enters or attacks, you may sacrifice an artifact. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BENTHIC_CRIMINOLOGISTS, "Benthic Criminologists", "{4}{U}", &["Merfolk", "Wizard"], 4, 5)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent().with_type(CardType::Artifact).you_control(),
                    },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature enters or attacks, you may sacrifice an artifact. If you do, draw a card."),
        )
}
