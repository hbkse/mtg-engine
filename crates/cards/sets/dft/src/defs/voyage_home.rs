use crate::ids::VOYAGE_HOME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Voyage Home: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// You draw three cards and gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOYAGE_HOME, "Voyage Home", "{5}{W}{U}")
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        ))
        .spell(
            vec![],
            Effect::seq(vec![Effect::draw(3), Effect::gain_life(3)]),
        )
}
