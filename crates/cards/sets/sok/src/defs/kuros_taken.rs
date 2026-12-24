use crate::helpers::*;
use crate::ids::KUROS_TAKEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Kuro's Taken: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// {1}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KUROS_TAKEN,
        "Kuro's Taken",
        "{1}{B}",
        &["Rat", "Samurai"],
        1,
        1,
    )
    .with_ability(Ability::bushido(1))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{B}: Regenerate this creature."),
    )
}
