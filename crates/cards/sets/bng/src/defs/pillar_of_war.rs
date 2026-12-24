use crate::ids::PILLAR_OF_WAR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Pillar of War: Defender
// As long as this creature is enchanted, it can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PILLAR_OF_WAR, "Pillar of War", "{3}", &["Golem"], 3, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
        .with_ability(Ability::as_long_as(
            mtg_engine_core::effect::Condition::Matches {
                what: mtg_engine_core::effect::Objects::This,
                filter: ObjectFilter::permanent().enchanted(true),
            },
            StaticAbility::AttackAsThoughNoDefender {
                filter: ObjectFilter::attached_self(),
            },
        ))
}
