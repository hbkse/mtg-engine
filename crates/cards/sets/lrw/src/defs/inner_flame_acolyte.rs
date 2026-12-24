use crate::ids::INNER_FLAME_ACOLYTE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Inner-Flame Acolyte: When this creature enters, target creature gets +2/+0 and gains haste until end of turn.
// Evoke {R} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INNER_FLAME_ACOLYTE,
        "Inner-Flame Acolyte",
        "{1}{R}{R}",
        &["Elemental", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 2, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
        .with_text("When this creature enters, target creature gets +2/+0 and gains haste until end of turn."),
    )
    .evoke("{R}")
}
