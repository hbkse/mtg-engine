use crate::helpers::*;
use crate::ids::RAKA_DISCIPLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Raka Disciple: {W}, {T}: Prevent the next 1 damage that would be dealt to any target this turn.
// {U}, {T}: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKA_DISCIPLE,
        "Raka Disciple",
        "{R}",
        &["Minotaur", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .with_text(
            "{W}, {T}: Prevent the next 1 damage that would be dealt to any target this turn.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("{U}, {T}: Target creature gains flying until end of turn."),
    )
}
