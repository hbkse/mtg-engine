use crate::ids::IMPRACTICAL_JOKE;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Impractical Joke: Damage can't be prevented this turn. Impractical Joke deals 3 damage to up to one target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IMPRACTICAL_JOKE, "Impractical Joke", "{R}").spell(
        vec![TargetSpec::object(creature_or_planeswalker()).optional()],
        Effect::seq(vec![
            Effect::this_turn_only(StaticAbility::damage_cant_be_prevented()),
            Effect::damage(3, 0),
        ]),
    )
}

/// "Creature or planeswalker".
fn creature_or_planeswalker() -> ObjectFilter {
    ObjectFilter::creature().with_type(Planeswalker)
}
