use crate::ids::TOUCAN_PUFFIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Toucan-Puffin: Flying
// When this creature enters, target creature you control gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOUCAN_PUFFIN, "Toucan-Puffin", "{2}{W}", &["Bird"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::pump(0, 2, 0),
            )
            .with_text("When this creature enters, target creature you control gets +2/+0 until end of turn."),
        )
}
