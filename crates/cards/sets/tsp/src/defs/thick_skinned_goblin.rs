use crate::helpers::*;
use crate::ids::THICK_SKINNED_GOBLIN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, ResolutionCost};
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Thick-Skinned Goblin: You may pay {0} rather than pay the echo cost for permanents you control.
// {R}: This creature gains protection from red until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THICK_SKINNED_GOBLIN,
        "Thick-Skinned Goblin",
        "{1}{R}",
        &["Goblin", "Shaman"],
        2,
        1,
    )
    // Rules 702.30a / 118.9.
    .with_ability(Ability::Static(StaticAbility::AlternativeEchoCost {
        filter: ObjectFilter::permanent().you_control(),
        cost: ResolutionCost::Mana {
            mana: ManaCost::parse("{0}").expect("a mana cost"),
            life: 0,
        },
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::gain_ability(
                Objects::This,
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Red)),
            ),
        )
        .with_text("{R}: This creature gains protection from red until end of turn."),
    )
}
