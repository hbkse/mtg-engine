use crate::helpers::*;
use crate::ids::SHIELD_SPHERE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Shield Sphere: Defender
// Whenever this creature blocks, put a -0/-1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIELD_SPHERE, "Shield Sphere", "{0}", &["Wall"], 0, 6)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
                vec![],
                put_counters(Objects::This, CounterKind::power_toughness(0, -1), 1),
            )
            .with_text("Whenever this creature blocks, put a -0/-1 counter on it."),
        )
}
