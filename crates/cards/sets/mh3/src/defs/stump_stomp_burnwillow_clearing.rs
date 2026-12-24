use crate::ids::STUMP_STOMP_BURNWILLOW_CLEARING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Stump Stomp: Target creature you control deals damage equal to its power to target creature or planeswalker you don't control.
// // Burnwillow Clearing: This land enters tapped.
// {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STUMP_STOMP_BURNWILLOW_CLEARING, "Stump Stomp", "{1}{R/G}")
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::creature_or_planeswalker().opponent_controls(),
            ],
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Target(1),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Power,
                },
            },
        )
        .with_modal_back_face(
            CardDefinition::land(STUMP_STOMP_BURNWILLOW_CLEARING, "Burnwillow Clearing")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana_of_choice(&[
                    ManaType::Red,
                    ManaType::Green,
                ])),
        )
}
