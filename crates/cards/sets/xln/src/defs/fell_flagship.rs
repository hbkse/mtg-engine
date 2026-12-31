use crate::helpers::*;
use crate::ids::FELL_FLAGSHIP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fell Flagship: Pirates you control get +1/+0.
// Whenever this Vehicle deals combat damage to a player, that player discards a card.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FELL_FLAGSHIP, "Fell Flagship", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(Ability::anthem(
            ObjectFilter::permanent().subtype("Pirate").you_control(),
            1,
            0,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                discard_for(1, PlayerRef::Triggering),
            )
            .with_text("Whenever this Vehicle deals combat damage to a player, that player discards a card."),
        )
        .with_ability(Ability::crew(3))
}
