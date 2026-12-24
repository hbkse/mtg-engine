use crate::ids::FLINT_GOLEM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Flint Golem: Whenever this creature becomes blocked, defending player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLINT_GOLEM, "Flint Golem", "{4}", &["Golem"], 2, 3)
        .also_type(CardType::Artifact)
        // Rule 509.3c.
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: None,
                },
                vec![],
                Effect::Mill {
                    player: PlayerRef::DefendingPlayer,
                    count: Amount::Fixed(3),
                },
            )
            .with_text(
                "Whenever this creature becomes blocked, defending player mills three cards.",
            ),
        )
}
