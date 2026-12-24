use crate::helpers::*;
use crate::ids::OASIS_RITUALIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Oasis Ritualist: {T}: Add one mana of any color.
// {T}, Exert this creature: Add two mana of any one color. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OASIS_RITUALIST,
        "Oasis Ritualist",
        "{3}{G}",
        &["Snake", "Druid"],
        2,
        4,
    )
    .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Choice {
        options: all_colors(),
        count: 1,
    })))
    // Rule 701.43a: exerting is part of the cost of this mana ability.
    .with_ability(mana_ability(
        vec![Cost::Tap, Cost::ExertThis],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 2,
        }),
    ))
}
