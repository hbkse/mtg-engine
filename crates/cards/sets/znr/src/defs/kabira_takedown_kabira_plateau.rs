use crate::helpers::*;
use crate::ids::KABIRA_TAKEDOWN_KABIRA_PLATEAU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kabira Takedown: Kabira Takedown deals damage equal to the number of creatures you control to target creature or planeswalker.
// // Kabira Plateau: This land enters tapped.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KABIRA_TAKEDOWN_KABIRA_PLATEAU, "Kabira Takedown", "{1}{W}")
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(ObjectFilter::creature().you_control()),
            },
        )
        .with_modal_back_face(
            CardDefinition::land(KABIRA_TAKEDOWN_KABIRA_PLATEAU, "Kabira Plateau")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana(ManaType::White)),
        )
}
