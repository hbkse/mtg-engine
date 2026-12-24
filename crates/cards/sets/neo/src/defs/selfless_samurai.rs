use crate::helpers::*;
use crate::ids::SELFLESS_SAMURAI;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Selfless Samurai: Whenever a Samurai or Warrior you control attacks alone, it gains lifelink until end of turn.
// Sacrifice this creature: Another target creature you control gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELFLESS_SAMURAI,
        "Selfless Samurai",
        "{1}{W}",
        &["Fox", "Samurai"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(samurai_or_warrior_you_control()),
            vec![],
            Effect::gain_keyword(Objects::Triggering, Keyword::Lifelink),
        )
        .with_text("Whenever a Samurai or Warrior you control attacks alone, it gains lifelink until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        )
        .with_text("Sacrifice this creature: Another target creature you control gains indestructible until end of turn. (Damage and effects that say \"destroy\" don't destroy it.)"),
    )
}
