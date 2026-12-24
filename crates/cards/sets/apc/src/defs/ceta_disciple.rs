use crate::helpers::*;
use crate::ids::CETA_DISCIPLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::TargetSpec;

// Ceta Disciple: {R}, {T}: Target creature gets +2/+0 until end of turn.
// {G}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CETA_DISCIPLE,
        "Ceta Disciple",
        "{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 0),
        )
        .with_text("{R}, {T}: Target creature gets +2/+0 until end of turn."),
    )
    .with_ability(mana_ability(
        vec![mana("{G}"), Cost::Tap],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
