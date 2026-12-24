use crate::ids::ARBOR_COLOSSUS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arbor Colossus: Reach
// {3}{G}{G}{G}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
// When this creature becomes monstrous, destroy target creature with flying an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARBOR_COLOSSUS, "Arbor Colossus", "{2}{G}{G}{G}", &["Giant"], 6, 6)
        .with_keywords(&[Keyword::Reach])
        .with_ability(Ability::monstrosity(3, "{3}{G}{G}{G}"))
        .with_ability(
            Ability::triggered(
                Trigger::becomes_monstrous(ObjectFilter::attached_self()),
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .with_keyword(Keyword::Flying)
                        .opponent_controls(),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature becomes monstrous, destroy target creature with flying an opponent controls."),
        )
}
