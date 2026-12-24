use crate::helpers::*;
use crate::ids::PEGASUS_GUARDIAN_RESCUE_THE_FOAL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Pegasus Guardian: Flying
// At the beginning of your end step, if a permanent you controlled left the battlefield this turn, create a 1/1 white Pegasus creature token with flying.
// // Rescue the Foal: Exile target creature you control, then return that card to the battlefield under its owner's control. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEGASUS_GUARDIAN_RESCUE_THE_FOAL,
        "Pegasus Guardian",
        "{5}{W}",
        &["Pegasus"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            revolt(),
            vec![],
            Effect::create_tokens(token("clb", token_ids::PEGASUS_1_1_WHITE), 1),
        )
        .with_text("At the beginning of your end step, if a permanent you controlled left the battlefield this turn, create a 1/1 white Pegasus creature token with flying."),
    )
    .with_adventure(
        CardDefinition::instant(
            PEGASUS_GUARDIAN_RESCUE_THE_FOAL,
            "Rescue the Foal",
            "{1}{W}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        ),
    )
}
