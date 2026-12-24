use crate::helpers::*;
use crate::ids::RIDGED_KUSITE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ridged Kusite: {1}{B}, {T}, Discard a card: Target creature gets +1/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIDGED_KUSITE,
        "Ridged Kusite",
        "{B}",
        &["Horror", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            ]),
        )
        .with_text("{1}{B}, {T}, Discard a card: Target creature gets +1/+0 and gains first strike until end of turn."),
    )
}
