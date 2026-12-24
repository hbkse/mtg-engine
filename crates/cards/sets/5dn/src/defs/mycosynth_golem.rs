use crate::helpers::*;
use crate::ids::MYCOSYNTH_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;

// Mycosynth Golem: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Artifact creature spells you cast have affinity for artifacts. (They cost {1} less to cast for each artifact you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYCOSYNTH_GOLEM, "Mycosynth Golem", "{11}", &["Golem"], 4, 5)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Affinity(artifact()))
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell()
                .with_type(CardType::Creature)
                .with(Predicate::Type(vec![CardType::Artifact])),
            ability: Box::new(Ability::Affinity(artifact())),
        }))
}
