use crate::helpers::*;
use crate::ids::COERCIVE_PORTAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Coercive Portal: Will of the council — At the beginning of your upkeep, starting with you, each player votes for carnage or homage. If carnage gets more votes, sacrifice this artifact and destroy all nonland permanents. If homage gets more votes or the vote is tied, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COERCIVE_PORTAL, "Coercive Portal", "{4}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::vote(&["carnage", "homage"]),
                Effect::If {
                    condition: Condition::more_votes(0, 1),
                    then: Box::new(Effect::seq(vec![
                        Effect::sacrifice(Objects::This),
                        Effect::Destroy(Objects::Matching(nonland_permanent())),
                    ])),
                    otherwise: Some(Box::new(Effect::draw(1))),
                },
            ]),
        )
        .with_text("Will of the council — At the beginning of your upkeep, starting with you, each player votes for carnage or homage. If carnage gets more votes, sacrifice this artifact and destroy all nonland permanents. If homage gets more votes or the vote is tied, draw a card."),
    )
}
