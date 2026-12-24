use crate::ids::EDGEWALL_INNKEEPER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Edgewall Innkeeper: Whenever you cast a creature spell that has an Adventure, draw a card. (It doesn't need to have gone on the adventure first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EDGEWALL_INNKEEPER,
        "Edgewall Innkeeper",
        "{G}",
        &["Human", "Peasant"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .with_adventure(),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a creature spell that has an Adventure, draw a card."),
    )
}
