use crate::helpers::*;
use crate::ids::ETERNAL_THIRST;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Eternal Thirst: Enchant creature
// Enchanted creature has lifelink and "Whenever a creature an opponent controls dies, put a +1/+1 counter on this creature." (Damage dealt by a creature with lifelink also causes its controller to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(ETERNAL_THIRST, "Eternal Thirst", "{1}{B}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Lifelink)),
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::dies(opponents_creature()),
                    vec![],
                    Effect::plus_one_counters_on_self(1),
                )
                .with_text("Whenever a creature an opponent controls dies, put a +1/+1 counter on this creature."),
            ),
        }))
}
