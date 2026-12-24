use crate::helpers::*;
use crate::ids::ETCHED_CHAMPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Etched Champion: Metalcraft — This creature has protection from each color as long as you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETCHED_CHAMPION,
        "Etched Champion",
        "{3}",
        &["Soldier"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(self_static(
        metalcraft(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            // Rule 702.16: from every colored source (at least one of the
            // five colors).
            ability: Box::new(Ability::ProtectionFrom(
                ObjectFilter::in_zone(FilterZone::Any)
                    .color(Color::White)
                    .color(Color::Blue)
                    .color(Color::Black)
                    .color(Color::Red)
                    .color(Color::Green),
            )),
        },
    ))
}
