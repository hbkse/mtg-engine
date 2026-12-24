use crate::ids::SKIN_INVASION_SKIN_SHEDDER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Skin Invasion: Enchant creature
// Enchanted creature attacks each combat if able.
// When enchanted creature dies, return this card to the battlefield transformed under your control.
// // Skin Shedder:
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SKIN_INVASION_SKIN_SHEDDER,
        "Skin Invasion",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    // Rule 400.7f: the Aura is found in the graveyard.
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::put_onto_battlefield_transformed(Objects::This, PlayerRef::Controller, None),
        )
        .with_text("When enchanted creature dies, return this card to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            SKIN_INVASION_SKIN_SHEDDER,
            "Skin Shedder",
            "",
            &["Insect", "Horror"],
            3,
            4,
        )
        .with_color_indicator(&[Color::Red]),
    )
}
