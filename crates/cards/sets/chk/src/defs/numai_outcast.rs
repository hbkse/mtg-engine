use crate::helpers::*;
use crate::ids::NUMAI_OUTCAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Numai Outcast: Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
// {B}, Pay 5 life: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NUMAI_OUTCAST,
        "Numai Outcast",
        "{3}{B}",
        &["Human", "Samurai"],
        1,
        1,
    )
    .with_ability(Ability::bushido(2))
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::PayLife(5)],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{B}, Pay 5 life: Regenerate this creature."),
    )
}
