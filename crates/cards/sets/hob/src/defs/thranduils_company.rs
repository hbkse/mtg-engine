use crate::helpers::*;
use crate::ids::THRANDUILS_COMPANY;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thranduil's Company: As long as you control another Elf, you may play an additional land on each of your turns.
// Landfall — Whenever a land you control enters, put two +1/+1 counters on target creature you control. It gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRANDUILS_COMPANY,
        "Thranduil's Company",
        "{2}{G}{U}",
        &["Elf", "Soldier"],
        3,
        4,
    )
    // Rule 305.2a.
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().subtype("Elf").other(), 1),
        StaticAbility::AdditionalLand,
    ))
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                plus_one(Objects::Target(0), 2),
                Effect::gain_keyword(Objects::Target(0), Vigilance),
            ]),
        )
        .with_text("Landfall — Whenever a land you control enters, put two +1/+1 counters on target creature you control. It gains vigilance until end of turn."),
    )
}
