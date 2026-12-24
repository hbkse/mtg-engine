use crate::helpers::*;
use crate::ids::THE_BRUTE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Brute: Enchant creature
// Enchanted creature gets +1/+0.
// {R}{R}{R}: Regenerate enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(THE_BRUTE, "The Brute", "{1}{R}", ObjectFilter::creature())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(
            Ability::activated(
                vec![mana("{R}{R}{R}")],
                vec![],
                Effect::regenerate(Objects::Attached),
            )
            .with_text("{R}{R}{R}: Regenerate enchanted creature."),
        )
}
