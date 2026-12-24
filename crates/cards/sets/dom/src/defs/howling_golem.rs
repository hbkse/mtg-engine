use crate::ids::HOWLING_GOLEM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Howling Golem: Whenever this creature attacks or blocks, each player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOWLING_GOLEM, "Howling Golem", "{3}", &["Golem"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_attacks(),
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: None,
                    },
                ]),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever this creature attacks or blocks, each player draws a card."),
        )
}
