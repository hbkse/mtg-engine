use crate::ids::MOLTEN_SENTRY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;

// Molten Sentry: As this creature enters, flip a coin. If the coin comes up heads, this creature enters as a 5/2 creature with haste. If it comes up tails, this creature enters as a 2/5 creature with defender.
pub fn card() -> CardDefinition {
    let enters_as = |p: i32, t: i32, keyword: Keyword| CharacteristicChanges {
        set_base_pt: Some((p, t)),
        add_abilities: vec![Ability::Keyword(keyword)],
        ..Default::default()
    };
    CardDefinition::creature(
        MOLTEN_SENTRY,
        "Molten Sentry",
        "{3}{R}",
        &["Elemental"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rules 705.1-705.2 / 208.2b.
    .with_ability(Ability::as_enters_flip_coin_becomes(
        enters_as(5, 2, Keyword::Haste),
        enters_as(2, 5, Keyword::Defender),
    ))
}
