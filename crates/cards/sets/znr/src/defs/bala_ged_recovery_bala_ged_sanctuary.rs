use crate::ids::BALA_GED_RECOVERY_BALA_GED_SANCTUARY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Bala Ged Recovery: Return target card from your graveyard to your hand.
// // Bala Ged Sanctuary: This land enters tapped.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        BALA_GED_RECOVERY_BALA_GED_SANCTUARY,
        "Bala Ged Recovery",
        "{2}{G}",
    )
    .spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
    .with_modal_back_face(
        CardDefinition::land(BALA_GED_RECOVERY_BALA_GED_SANCTUARY, "Bala Ged Sanctuary")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana(ManaType::Green)),
    )
}
