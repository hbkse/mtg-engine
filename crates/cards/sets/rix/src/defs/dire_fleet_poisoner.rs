use crate::ids::DIRE_FLEET_POISONER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dire Fleet Poisoner: Flash
// Deathtouch
// When this creature enters, target attacking Pirate you control gets +1/+1 and gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIRE_FLEET_POISONER,
        "Dire Fleet Poisoner",
        "{1}{B}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Pirate")
                    .you_control()
                    .attacking(),
            )],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            ]),
        )
        .with_text("When this creature enters, target attacking Pirate you control gets +1/+1 and gains deathtouch until end of turn."),
    )
}
