use crate::helpers::*;
use crate::ids::RESOLUTE_WATCHDOG;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Resolute Watchdog: Defender
// {1}, Sacrifice this creature: Target creature you control gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RESOLUTE_WATCHDOG, "Resolute Watchdog", "{W}", &["Dog"], 1, 3)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![TargetSpec::creature().you_control()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            )
            .with_text("{1}, Sacrifice this creature: Target creature you control gains indestructible until end of turn."),
        )
}
