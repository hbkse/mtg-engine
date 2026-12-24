use crate::helpers::*;
use crate::ids::BRIA_RIPTIDE_ROGUE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bria, Riptide Rogue: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Other creatures you control have prowess. (If a creature has multiple instances of prowess, each triggers separately.)
// Whenever you cast a noncreature spell, target creature you control can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIA_RIPTIDE_ROGUE,
        "Bria, Riptide Rogue",
        "{2}{U}{R}",
        &["Otter", "Rogue"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::prowess())
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other(),
        ability: Box::new(Ability::prowess()),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("Whenever you cast a noncreature spell, target creature you control can't be blocked this turn."),
    )
}
