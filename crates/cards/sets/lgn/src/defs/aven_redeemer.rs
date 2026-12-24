use crate::ids::AVEN_REDEEMER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aven Redeemer: Flying
// {T}: Prevent the next 2 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_REDEEMER,
        "Aven Redeemer",
        "{3}{W}",
        &["Bird", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
        )
        .with_text("{T}: Prevent the next 2 damage that would be dealt to any target this turn."),
    )
}
