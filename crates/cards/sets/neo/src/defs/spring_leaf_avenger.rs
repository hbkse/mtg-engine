use crate::helpers::*;
use crate::ids::SPRING_LEAF_AVENGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Spring-Leaf Avenger: Ninjutsu {3}{G} ({3}{G}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever this creature deals combat damage to a player, return target permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPRING_LEAF_AVENGER,
        "Spring-Leaf Avenger",
        "{3}{G}{G}",
        &["Insect", "Ninja"],
        6,
        5,
    )
    .with_ability(Ability::ninjutsu("{3}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Whenever this creature deals combat damage to a player, return target permanent card from your graveyard to your hand."),
    )
}
