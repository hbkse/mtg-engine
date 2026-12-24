use crate::helpers::*;
use crate::ids::SALVAGER_OF_RUIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Salvager of Ruin: Sacrifice this creature: Choose target permanent card in your graveyard that was put there from the battlefield this turn. Return it to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SALVAGER_OF_RUIN, "Salvager of Ruin", "{3}", &["Construct"], 2, 1)
        .also_type(Artifact)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::object(
                    permanent_card(FilterZone::Graveyard)
                        .you_control()
                        .put_into_graveyard_from_battlefield_this_turn(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("Sacrifice this creature: Choose target permanent card in your graveyard that was put there from the battlefield this turn. Return it to your hand."),
        )
}
