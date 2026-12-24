use crate::ids::LIABILITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Liability: Whenever a nontoken permanent is put into a player's graveyard from the battlefield, that player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIABILITY, "Liability", "{1}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().token(false),
                FilterZone::Battlefield,
            ),
            vec![],
            // "That player" is the owner of the graveyard (rule 400.3).
            Effect::LoseLife {
                player: PlayerRef::OwnerOf(That::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a nontoken permanent is put into a player's graveyard from the battlefield, that player loses 1 life."),
    )
}
