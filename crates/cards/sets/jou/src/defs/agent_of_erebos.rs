use crate::helpers::*;
use crate::ids::AGENT_OF_EREBOS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Agent of Erebos: Constellation — Whenever this creature or another enchantment you control enters, exile target player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AGENT_OF_EREBOS, "Agent of Erebos", "{3}{B}", &["Zombie"], 2, 2)
        .also_type(CardType::Enchantment)
        .with_ability(
            Ability::triggered(
                constellation_with_this(),
                vec![TargetSpec::player()],
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard().controlled_by_target(0),
                )),
            )
            .with_text("Constellation — Whenever this creature or another enchantment you control enters, exile target player's graveyard."),
        )
}
