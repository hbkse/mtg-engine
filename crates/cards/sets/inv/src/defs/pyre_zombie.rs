use crate::helpers::*;
use crate::ids::PYRE_ZOMBIE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Pyre Zombie: At the beginning of your upkeep, if this card is in your graveyard, you may pay {1}{B}{B}. If you do, return it to your hand.
// {1}{R}{R}, Sacrifice this creature: It deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PYRE_ZOMBIE, "Pyre Zombie", "{1}{B}{R}", &["Zombie"], 2, 1)
        // Rule 113.6k: it works from the graveyard.
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::your_upkeep(),
                // Rule 603.4: checked again as it resolves.
                Some(Condition::this_card_in_your_graveyard()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}{B}{B}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your upkeep, if this card is in your graveyard, you may pay {1}{B}{B}. If you do, return it to your hand."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}{R}"), Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("{1}{R}{R}, Sacrifice this creature: It deals 2 damage to any target."),
        )
}
