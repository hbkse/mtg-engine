use crate::helpers::*;
use crate::ids::LIMESTONE_GOLEM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Limestone Golem: {2}, Sacrifice this creature: Target player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIMESTONE_GOLEM, "Limestone Golem", "{6}", &["Golem"], 3, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![TargetSpec::player()],
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{2}, Sacrifice this creature: Target player draws a card."),
        )
}
