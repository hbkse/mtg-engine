use crate::helpers::*;
use crate::ids::NYLEA_GOD_OF_THE_HUNT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Nylea, God of the Hunt: Indestructible
// As long as your devotion to green is less than five, Nylea isn't a creature.
// Other creatures you control have trample.
// {3}{G}: Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NYLEA_GOD_OF_THE_HUNT,
        "Nylea, God of the Hunt",
        "{3}{G}",
        &["God"],
        6,
        6,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Green], 5))
    .with_ability(Ability::grant(
        creatures_you_control().other(),
        Keyword::Trample,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 2),
        )
        .with_text("{3}{G}: Target creature gets +2/+2 until end of turn."),
    )
}
