use crate::helpers::*;
use crate::ids::BANES_INVOKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bane's Invoker: Wind Walk — {8}: Up to two target creatures each get +2/+2 and gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BANES_INVOKER,
        "Bane's Invoker",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{8}")],
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::pump(Objects::EachTarget, 2, 2),
                Effect::gain_keyword(Objects::EachTarget, Keyword::Flying),
            ]),
        )
        .with_text("Wind Walk — {8}: Up to two target creatures each get +2/+2 and gain flying until end of turn."),
    )
}
