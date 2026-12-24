use crate::ids::CEPHALID_CONSTABLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cephalid Constable: Whenever this creature deals combat damage to a player, return up to that many target permanents that player controls to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEPHALID_CONSTABLE,
        "Cephalid Constable",
        "{1}{U}{U}",
        &["Octopus", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            // Rule 601.2c: "up to that many", the damage dealt.
            vec![TargetSpec::object(ObjectFilter::permanent().triggering_player_controls())
                .up_to(Amount::EventAmount)],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_text("Whenever this creature deals combat damage to a player, return up to that many target permanents that player controls to their owner's hand."),
    )
}
