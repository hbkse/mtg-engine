use crate::helpers::*;
use crate::ids::CAPTAIN_AMERICA_STEVE_ROGERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Captain America, Steve Rogers: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// Whenever Captain America attacks, put a +1/+1 counter on another target creature you control. That creature gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_AMERICA_STEVE_ROGERS,
        "Captain America, Steve Rogers",
        "{3}{W}{W}",
        &["Human", "Soldier", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::seq(vec![
                plus_counter(0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            ]),
        )
        .with_text("Whenever Captain America attacks, put a +1/+1 counter on another target creature you control. That creature gains indestructible until end of turn."),
    )
}
