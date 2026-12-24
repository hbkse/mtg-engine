use crate::ids::RADIANT_PERFORMER;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Radiant Performer: Flash
// When this creature enters, if you cast it from your hand, choose target spell or ability that targets only a single permanent or player. Copy that spell or ability for each other permanent or player the spell or ability could target. Each copy targets a different one of those permanents and players.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RADIANT_PERFORMER,
        "Radiant Performer",
        "{3}{R}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::CastFromHand,
            vec![TargetSpec::spell_or_ability_that_targets_only_one()],
            Effect::copy_spell_for_each_other_target(0),
        )
        .with_text("When this creature enters, if you cast it from your hand, choose target spell or ability that targets only a single permanent or player. Copy that spell or ability for each other permanent or player the spell or ability could target. Each copy targets a different one of those permanents and players."),
    )
}
