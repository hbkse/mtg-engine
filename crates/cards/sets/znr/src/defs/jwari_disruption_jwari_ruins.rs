use crate::helpers::*;
use crate::ids::JWARI_DISRUPTION_JWARI_RUINS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Jwari Disruption: Counter target spell unless its controller pays {1}.
// // Jwari Ruins: This land enters tapped.
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JWARI_DISRUPTION_JWARI_RUINS, "Jwari Disruption", "{1}{U}")
        .spell(
            vec![TargetSpec::spell()],
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
        )
        .with_modal_back_face(
            CardDefinition::land(JWARI_DISRUPTION_JWARI_RUINS, "Jwari Ruins")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana(ManaType::Blue)),
        )
}
