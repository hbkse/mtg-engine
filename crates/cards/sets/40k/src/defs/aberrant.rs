use crate::helpers::*;
use crate::ids::ABERRANT;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Aberrant: Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.)
// Trample
// Heavy Power Hammer — Whenever this creature deals combat damage to a player, destroy target artifact or enchantment that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABERRANT,
        "Aberrant",
        "{X}{1}{G}",
        &["Tyranid", "Mutant"],
        0,
        0,
    )
    .ravenous()
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                artifact_or_enchantment().triggering_player_controls(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Heavy Power Hammer — Whenever this creature deals combat damage to a player, destroy target artifact or enchantment that player controls."),
    )
}
