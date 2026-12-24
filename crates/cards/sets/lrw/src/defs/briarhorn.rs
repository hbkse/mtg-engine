use crate::ids::BRIARHORN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Briarhorn: Flash
// When this creature enters, target creature gets +3/+3 until end of turn.
// Evoke {1}{G} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRIARHORN, "Briarhorn", "{3}{G}", &["Elemental"], 3, 3)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::pump(0, 3, 3),
            )
            .with_text("When this creature enters, target creature gets +3/+3 until end of turn."),
        )
        .evoke("{1}{G}")
}
