use crate::ids::LUCKY_OFFERING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lucky Offering: Destroy target artifact with mana value 3 or less. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LUCKY_OFFERING, "Lucky Offering", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .max_mana_value(3),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::gain_life(3),
        ]),
    )
}
