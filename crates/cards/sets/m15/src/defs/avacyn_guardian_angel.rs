use crate::helpers::*;
use crate::ids::AVACYN_GUARDIAN_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

/// "Choose a color; prevent all damage that would be dealt to [target 0]
/// this turn by sources of that color" (rule 615.9: the color is checked as
/// the damage would be dealt).
fn prevent_by_chosen_color() -> Effect {
    Effect::seq(vec![
        Effect::ChooseColor,
        DamageShield::to(DamageTo::Target(0))
            .from_sources(ObjectFilter::permanent().chosen_color())
            .effect(),
    ])
}

// Avacyn, Guardian Angel: Flying, vigilance
// {1}{W}: Prevent all damage that would be dealt to another target creature this turn by sources of the color of your choice.
// {5}{W}{W}: Prevent all damage that would be dealt to target player or planeswalker this turn by sources of the color of your choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVACYN_GUARDIAN_ANGEL,
        "Avacyn, Guardian Angel",
        "{2}{W}{W}{W}",
        &["Angel"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Flying, Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            prevent_by_chosen_color(),
        )
        .with_text("{1}{W}: Prevent all damage that would be dealt to another target creature this turn by sources of the color of your choice."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{W}{W}")],
            vec![TargetSpec::player_or_planeswalker()],
            prevent_by_chosen_color(),
        )
        .with_text("{5}{W}{W}: Prevent all damage that would be dealt to target player or planeswalker this turn by sources of the color of your choice."),
    )
}
