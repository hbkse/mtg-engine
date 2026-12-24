use crate::helpers::*;
use crate::ids::FIRE_NATION_CADETS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Fire Nation Cadets: This creature has firebending 2 as long as there's a Lesson card in your graveyard. (Whenever this creature attacks, add {R}{R}. This mana lasts until end of combat.)
// {2}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_NATION_CADETS,
        "Fire Nation Cadets",
        "{R}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(self_static(
        lessons(1),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::firebending(2)),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{2}"))],
            vec![],
            Effect::pump_self(1, 0),
        )
        .with_text("{2}: This creature gets +1/+0 until end of turn."),
    )
}
