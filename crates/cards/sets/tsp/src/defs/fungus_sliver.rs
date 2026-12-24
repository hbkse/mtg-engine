use crate::helpers::*;
use crate::ids::FUNGUS_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Fungus Sliver: All Sliver creatures have "Whenever this creature is dealt damage, put a +1/+1 counter on it." (It must survive the damage to get the counter.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FUNGUS_SLIVER,
        "Fungus Sliver",
        "{3}{G}",
        &["Fungus", "Sliver"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().subtype("Sliver"),
        ability: Box::new(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                vec![],
                plus_one_counter_on(Objects::This),
            )
            .with_text("Whenever this creature is dealt damage, put a +1/+1 counter on it."),
        ),
    }))
}
