use crate::ids::FLOURISHING_STRIKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flourishing Strike: Choose one —
// • Flourishing Strike deals 5 damage to target creature with flying.
// • Target creature gets +3/+3 until end of turn.
// Entwine {2}{G} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLOURISHING_STRIKE, "Flourishing Strike", "{1}{G}")
        .with_ability(Ability::entwine("{2}{G}"))
        .modal(vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::creature().with_keyword(Keyword::Flying),
                )],
                Effect::damage(5, 0),
            ),
            (vec![TargetSpec::creature()], Effect::pump(0, 3, 3)),
        ])
}
