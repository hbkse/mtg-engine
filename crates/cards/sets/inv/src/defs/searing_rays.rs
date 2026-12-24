use crate::helpers::*;
use crate::ids::SEARING_RAYS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Searing Rays: Choose a color. Searing Rays deals damage to each player equal to the number of creatures of that color that player controls.
pub fn card() -> CardDefinition {
    let chosen = || ObjectFilter::creature().chosen_color();
    CardDefinition::sorcery(SEARING_RAYS, "Searing Rays", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseColor,
            // Rule 120.4: one damage event, dealt to both at the same time.
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (
                        DamageTo::Players(PlayerRef::Controller),
                        count(chosen().you_control()),
                    ),
                    (
                        DamageTo::Players(PlayerRef::EachOpponent),
                        count(chosen().opponent_controls()),
                    ),
                ],
            ),
        ]),
    )
}
