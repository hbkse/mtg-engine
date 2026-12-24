use crate::helpers::*;
use crate::ids::RADIANT_SERRA_ARCHANGEL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Radiant, Serra Archangel: Flying
// Tap another untapped creature you control with flying: Radiant gains protection from the color of your choice until end of turn.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RADIANT_SERRA_ARCHANGEL,
        "Radiant, Serra Archangel",
        "{6}{W}",
        &["Angel"],
        6,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Partner])
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                creatures_you_control()
                    .with_keyword(Keyword::Flying)
                    .tapped(false)
                    .other(),
                1,
            )],
            vec![],
            Effect::seq(vec![
                Effect::ChooseColor,
                Effect::gain_ability(
                    Objects::This,
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ),
            ]),
        )
        .with_text("Tap another untapped creature you control with flying: Radiant gains protection from the color of your choice until end of turn."),
    )
}
