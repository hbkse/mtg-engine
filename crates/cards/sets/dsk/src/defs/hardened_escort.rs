use crate::helpers::*;
use crate::ids::HARDENED_ESCORT;
use mtg_engine_core::ability::{Ability, Keyword::Indestructible, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hardened Escort: Whenever this creature attacks, another target creature you control gets +1/+0 and gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARDENED_ESCORT,
        "Hardened Escort",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::gain_keyword(Objects::Target(0), Indestructible),
            ]),
        )
        .with_text("Whenever this creature attacks, another target creature you control gets +1/+0 and gains indestructible until end of turn."),
    )
}
