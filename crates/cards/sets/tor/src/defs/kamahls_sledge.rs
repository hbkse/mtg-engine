use crate::helpers::*;
use crate::ids::KAMAHLS_SLEDGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Kamahl's Sledge: Kamahl's Sledge deals 4 damage to target creature.
// Threshold — If there are seven or more cards in your graveyard, instead Kamahl's Sledge deals 4 damage to that creature and 4 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KAMAHLS_SLEDGE, "Kamahl's Sledge", "{5}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            threshold(),
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::Fixed(4)),
                    (
                        DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                        Amount::Fixed(4),
                    ),
                ],
            ),
            Effect::damage(4, 0),
        ),
    )
}
