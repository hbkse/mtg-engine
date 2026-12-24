use crate::ids::LIGHT_PAWS_EMPERORS_VOICE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Light-Paws, Emperor's Voice: Whenever an Aura you control enters, if you cast it, you may search your library for an Aura card with mana value less than or equal to that Aura and with a different name than each Aura you control, put that card onto the battlefield attached to Light-Paws, then shuffle.
pub fn card() -> CardDefinition {
    let auras_you_control = || ObjectFilter::permanent().subtype("Aura").you_control();
    CardDefinition::creature(
        LIGHT_PAWS_EMPERORS_VOICE,
        "Light-Paws, Emperor's Voice",
        "{1}{W}",
        &["Fox", "Advisor"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::enters(auras_you_control()),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::permanent().cast_by(ControllerFilter::You),
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library()
                        .subtype("Aura")
                        .max_mana_value_amount(Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::ManaValue,
                        })
                        .different_name_from(auras_you_control()),
                    1,
                    CardDestination::BattlefieldAttachedToSource,
                )),
            },
        )
        .with_text("Whenever an Aura you control enters, if you cast it, you may search your library for an Aura card with mana value less than or equal to that Aura and with a different name than each Aura you control, put that card onto the battlefield attached to Light-Paws, then shuffle."),
    )
}
