use crate::helpers::{put_counters, stun};
use crate::ids::SUPPRESSION_RAY_ORDERLY_PLAZA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Suppression Ray: Tap all creatures target player controls. You may pay any amount of {E}. If you do, choose up to that many creatures tapped this way. Put a stun counter on each of them. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// // Orderly Plaza: This land enters tapped.
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        SUPPRESSION_RAY_ORDERLY_PLAZA,
        "Suppression Ray",
        "{3}{W/U}{W/U}",
    )
    .spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // Only creatures that became tapped are "tapped this way"
            // (701.26a, ruling).
            Effect::Tap(Objects::Matching(
                ObjectFilter::creature().controlled_by_target(0),
            ))
            .named("tapped"),
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::AnyAmountOfEnergy,
                then: Some(Box::new(Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::creature().among(Objects::named("tapped")),
                        // Rule 107.14: the amount paid.
                        count: Amount::X,
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    put_counters(Objects::named("chosen"), stun(), 1),
                ]))),
                otherwise: None,
            },
        ]),
    )
    .with_modal_back_face(
        CardDefinition::land(SUPPRESSION_RAY_ORDERLY_PLAZA, "Orderly Plaza")
            .with_ability(Ability::enters_tapped())
            .with_ability(Ability::tap_for_mana_of_choice(&[
                ManaType::White,
                ManaType::Blue,
            ])),
    )
}
