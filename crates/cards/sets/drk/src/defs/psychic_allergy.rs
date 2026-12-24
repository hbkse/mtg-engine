use crate::helpers::*;
use crate::ids::PSYCHIC_ALLERGY;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Psychic Allergy: As this enchantment enters, choose a color.
// At the beginning of each opponent's upkeep, this enchantment deals X damage to that player, where X is the number of nontoken permanents of the chosen color they control.
// At the beginning of your upkeep, destroy this enchantment unless you sacrifice two Islands.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PSYCHIC_ALLERGY, "Psychic Allergy", "{3}{U}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Opponent),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: count(
                        ObjectFilter::permanent()
                            .token(false)
                            .chosen_color()
                            .triggering_player_controls(),
                    ),
                },
            )
            .with_text("At the beginning of each opponent's upkeep, this enchantment deals X damage to that player, where X is the number of nontoken permanents of the chosen color they control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::SacrificeSeveral {
                        filter: ObjectFilter::permanent().subtype("Island").you_control(),
                        count: 2,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::Destroy(Objects::This))),
                },
            )
            .with_text("At the beginning of your upkeep, destroy this enchantment unless you sacrifice two Islands."),
        )
}
