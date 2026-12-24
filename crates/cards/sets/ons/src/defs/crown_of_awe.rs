use crate::helpers::*;
use crate::ids::CROWN_OF_AWE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Crown of Awe: Enchant creature
// Enchanted creature has protection from black and from red.
// Sacrifice this Aura: Enchanted creature and other creatures that share a creature type with it gain protection from black and from red until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CROWN_OF_AWE,
        "Crown of Awe",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(have(ObjectFilter::attached(), protection(Color::Black)))
    .with_ability(have(ObjectFilter::attached(), protection(Color::Red)))
    .with_ability(crown(
        |them| {
            Effect::seq(vec![
                Effect::gain_ability(them.clone(), protection(Color::Black)),
                Effect::gain_ability(them, protection(Color::Red)),
            ])
        },
        "Sacrifice this Aura: Enchanted creature and other creatures that share a creature type with it gain protection from black and from red until end of turn.",
    ))
}

/// "Protection from [color]" (rule 702.16g: two of them are two abilities).
fn protection(color: Color) -> Ability {
    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(color))
}
