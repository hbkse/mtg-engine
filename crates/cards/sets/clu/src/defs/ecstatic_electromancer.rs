use crate::ids::ECSTATIC_ELECTROMANCER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Ecstatic Electromancer: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Whenever this creature enters or attacks, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ECSTATIC_ELECTROMANCER, "Ecstatic Electromancer", "{1}{U/R}{U/R}", &["Goblin", "Wizard"], 2, 3)
        .with_ability(Ability::prowess())
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature enters or attacks, you may discard a card. If you do, draw a card."),
        )
}
