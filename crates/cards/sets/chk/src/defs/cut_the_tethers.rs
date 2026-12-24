use crate::helpers::*;
use crate::ids::CUT_THE_TETHERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;

// Cut the Tethers: For each Spirit, return it to its owner's hand unless that player pays {3}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CUT_THE_TETHERS, "Cut the Tethers", "{2}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 101.4: each player in turn decides for the Spirits they own; the
            // ones not paid for are returned together.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ForEachObject {
                    what: Objects::Matching(
                        ObjectFilter::permanent()
                            .subtype("Spirit")
                            .owned_by(ControllerFilter::ThatPlayer),
                    ),
                    effect: Box::new(Effect::PayOrElse {
                        payer: PlayerRef::ThatPlayer,
                        cost: ResolutionCost::Mana {
                            mana: cost("{3}"),
                            life: 0,
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::call(
                            "unpaid",
                            Objects::Matching(ObjectFilter::permanent().any_of(vec![
                                ObjectFilter::permanent().among(Objects::named("unpaid")),
                                ObjectFilter::permanent().among(Objects::Affected),
                            ])),
                        ))),
                    }),
                }),
            },
            Effect::ReturnToHand(Objects::named("unpaid")),
        ]),
    )
}
