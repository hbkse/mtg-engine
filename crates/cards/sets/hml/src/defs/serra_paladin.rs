use crate::helpers::*;
use crate::ids::SERRA_PALADIN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Serra Paladin: {T}: Prevent the next 1 damage that would be dealt to any target this turn.
// {1}{W}{W}, {T}: Target creature gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERRA_PALADIN,
        "Serra Paladin",
        "{2}{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .with_text("{T}: Prevent the next 1 damage that would be dealt to any target this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Vigilance),
        )
        .with_text("{1}{W}{W}, {T}: Target creature gains vigilance until end of turn."),
    )
}
