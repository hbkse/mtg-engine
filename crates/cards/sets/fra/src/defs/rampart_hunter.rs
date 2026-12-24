use crate::ids::RAMPART_HUNTER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rampart Hunter: Deathtouch When this creature enters, target creature gets +2/+2 and gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAMPART_HUNTER, "Rampart Hunter", "{3}{B}", &["Horror"], 3, 3)
        .with_keywords(&[Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::pump(0, 2, 2),
                    Effect::gain_keyword(Objects::Target(0), Deathtouch),
                ]),
            )
            .with_text("When this creature enters, target creature gets +2/+2 and gains deathtouch until end of turn."),
        )
}
