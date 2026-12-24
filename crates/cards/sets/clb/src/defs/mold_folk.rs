use crate::helpers::*;
use crate::ids::MOLD_FOLK;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mold Folk: Lifelink
// Mold Harvest — {1}, Sacrifice another creature or an artifact: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(MOLD_FOLK, "Mold Folk", "{1}{B}", &["Fungus", "Warrior"], 1, 1)
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().any_of(vec![
                    any().with_type(CardType::Creature).other(),
                    any().with_type(CardType::Artifact),
                ])),
            ],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Mold Harvest — {1}, Sacrifice another creature or an artifact: Put a +1/+1 counter on this creature."),
    )
}
