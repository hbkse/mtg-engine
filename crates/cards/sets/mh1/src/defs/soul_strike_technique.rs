use crate::ids::SOUL_STRIKE_TECHNIQUE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Soul-Strike Technique: Enchant creature
// Enchanted creature gets +1/+1 and has vigilance.
// When enchanted creature dies, manifest the top card of your library. (Put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SOUL_STRIKE_TECHNIQUE,
        "Soul-Strike Technique",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::manifest_top(1),
        )
        .with_text("When enchanted creature dies, manifest the top card of your library."),
    )
}
