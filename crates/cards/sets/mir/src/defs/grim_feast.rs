use crate::ids::GRIM_FEAST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Grim Feast: At the beginning of your upkeep, this enchantment deals 1 damage to you.
// Whenever a creature is put into an opponent's graveyard from the battlefield, you gain life equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRIM_FEAST, "Grim Feast", "{1}{B}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::damage(1, DamageTo::Players(PlayerRef::Controller)),
            )
            .with_text("At the beginning of your upkeep, this enchantment deals 1 damage to you."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::creature().owned_by(ControllerFilter::Opponent),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Toughness,
                    },
                },
            )
            .with_text("Whenever a creature is put into an opponent's graveyard from the battlefield, you gain life equal to its toughness."),
        )
}
