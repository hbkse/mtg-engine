use crate::helpers::*;
use crate::ids::CAMPAIGN_OF_VENGEANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Campaign of Vengeance: Whenever a creature you control attacks, defending player loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CAMPAIGN_OF_VENGEANCE, "Campaign of Vengeance", "{3}{W}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control()),
                vec![],
                // Two-player exactness: the defending player is the opponent.
                Effect::seq(vec![lose(1, PlayerRef::EachOpponent), Effect::gain_life(1)]),
            )
            .with_text("Whenever a creature you control attacks, defending player loses 1 life and you gain 1 life."),
        )
}
