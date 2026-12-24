use crate::helpers::*;
use crate::ids::STINGERQUILL_CHARM;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Stingerquill Charm: Choose one — • Stingerquill Charm deals 3 damage to any target. • Target creature gains first strike and deathtouch until end of turn. • Create a 2/2 colorless Wizard Soldier creature token named Cadet. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STINGERQUILL_CHARM, "Stingerquill Charm", "{B}{R}").modal(vec![
        (vec![TargetSpec::any_target()], Effect::damage(3, 0)),
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), FirstStrike),
                Effect::gain_keyword(Objects::Target(0), Deathtouch),
            ]),
        ),
        (
            vec![],
            Effect::seq(vec![
                create_cadet().named("created"),
                Effect::gain_keyword(Objects::named("created"), Haste),
            ]),
        ),
    ])
}
