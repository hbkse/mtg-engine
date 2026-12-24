use crate::helpers::*;
use crate::ids::CURSED_RONIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cursed Ronin: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURSED_RONIN,
        "Cursed Ronin",
        "{3}{B}",
        &["Human", "Samurai"],
        1,
        1,
    )
    .with_ability(Ability::bushido(1))
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
}
