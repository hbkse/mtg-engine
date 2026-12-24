use crate::ids::AXGARD_CAVALRY;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Axgard Cavalry: {T}: Target creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AXGARD_CAVALRY,
        "Axgard Cavalry",
        "{1}{R}",
        &["Dwarf", "Berserker"],
        2,
        2,
    )
    .with_ability(Ability::activated(
        vec![Cost::Tap],
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Haste),
    ).with_text("{T}: Target creature gains haste until end of turn. (It can attack and {T} this turn.)"))
}
