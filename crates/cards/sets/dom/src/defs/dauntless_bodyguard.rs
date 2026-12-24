use crate::helpers::*;
use crate::ids::DAUNTLESS_BODYGUARD;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dauntless Bodyguard: As this creature enters, choose another creature you control.
// Sacrifice this creature: The chosen creature gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUNTLESS_BODYGUARD,
        "Dauntless Bodyguard",
        "{W}",
        &["Human", "Knight"],
        2,
        1,
    )
    // Rules 614.12a / 607.2.
    .with_ability(Ability::as_enters_choose_object(
        creatures_you_control().other(),
        Some(Effect::Remember(Objects::named("chosen"))),
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::creature().remembered_by_source()),
                Keyword::Indestructible,
            ),
        )
        .with_text(
            "Sacrifice this creature: The chosen creature gains indestructible until end of turn.",
        ),
    )
}
