use crate::helpers::*;
use crate::ids::DRAGON_BREATH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dragon Breath: Enchant creature
// Enchanted creature has haste.
// {R}: Enchanted creature gets +1/+0 until end of turn.
// When a creature with mana value 6 or greater enters, you may return this card from your graveyard to the battlefield attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DRAGON_BREATH,
        "Dragon Breath",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::pump(Objects::Attached, 1, 0),
        )
        .with_text("{R}: Enchanted creature gets +1/+0 until end of turn."),
    )
    .with_ability(returns_attached_to_a_big_creature())
}
