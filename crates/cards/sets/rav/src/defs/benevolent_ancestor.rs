use crate::ids::BENEVOLENT_ANCESTOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Benevolent Ancestor: Defender (This creature can't attack.)
// {T}: Prevent the next 1 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENEVOLENT_ANCESTOR,
        "Benevolent Ancestor",
        "{2}{W}",
        &["Spirit"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .with_text("{T}: Prevent the next 1 damage that would be dealt to any target this turn."),
    )
}
