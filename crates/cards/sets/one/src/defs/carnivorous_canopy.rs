use crate::ids::CARNIVOROUS_CANOPY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Carnivorous Canopy: Destroy target artifact, enchantment, or creature with flying. If that permanent's mana value was 3 or less, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::sorcery(CARNIVOROUS_CANOPY, "Carnivorous Canopy", "{2}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            any().with_type(CardType::Artifact),
            any().with_type(CardType::Enchantment),
            any()
                .with_type(CardType::Creature)
                .with_keyword(Keyword::Flying),
        ]))],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // "Was": judged as it last existed on the battlefield (608.2h).
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().max_mana_value(3),
                },
                Effect::Proliferate,
            ),
        ]),
    )
}
