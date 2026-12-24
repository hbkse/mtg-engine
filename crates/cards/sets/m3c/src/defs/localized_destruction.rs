use crate::helpers::*;
use crate::ids::LOCALIZED_DESTRUCTION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Localized Destruction: You get {E} (an energy counter), then you may pay one or more {E}. If you do, each creature you control with power equal to the amount of {E} paid this way gains indestructible until end of turn.
// Destroy all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LOCALIZED_DESTRUCTION, "Localized Destruction", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::energy(PlayerRef::Controller, 1),
            // Rules 107.14 / 118.12: the amount, X from here on, is chosen as
            // it resolves.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::AnyAmountOfEnergy,
                then: Some(Box::new(Effect::gain_keyword(
                    Objects::Matching(
                        creatures_you_control()
                            .min_power_amount(Amount::X)
                            .max_power_amount(Amount::X),
                    ),
                    Keyword::Indestructible,
                ))),
                otherwise: None,
            },
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        ]),
    )
}
