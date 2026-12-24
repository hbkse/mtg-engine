use crate::ids::SAVOR_THE_MOMENT;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Savor the Moment: Take an extra turn after this one. Skip the untap step of that turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAVOR_THE_MOMENT, "Savor the Moment", "{1}{U}{U}").spell(
        vec![],
        // Rules 500.7 / 614.10.
        Effect::ExtraTurn {
            player: PlayerRef::Controller,
            rules: vec![StaticAbility::SkipStep {
                who: Who::You,
                step: Step::Untap,
            }],
        },
    )
}
