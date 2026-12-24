use crate::ids::RADIANT_GRACE_RADIANT_RESTRAINTS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Radiant Grace: Enchant creature
// Enchanted creature gets +1/+0 and has vigilance.
// When enchanted creature dies, return this card to the battlefield transformed under your control attached to target opponent.
// // Radiant Restraints: Enchant player
// Creatures enchanted player controls enter tapped.
pub fn card() -> CardDefinition {
    let restraints = CardDefinition::aura_enchanting_player(
        RADIANT_GRACE_RADIANT_RESTRAINTS,
        "Radiant Restraints",
        "",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_color_indicator(&[Color::White])
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: ObjectFilter::creature().controlled_by_enchanted_player(),
    }));
    CardDefinition::aura(
        RADIANT_GRACE_RADIANT_RESTRAINTS,
        "Radiant Grace",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
    // Rules 712.11a / 303.4f / 702.5d: it enters attached to that player.
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![TargetSpec::opponent()],
            Effect::put_onto_battlefield_transformed(Objects::This, PlayerRef::Controller, None)
                .attached_to_player(PlayerRef::Target(0)),
        )
        .with_text("When enchanted creature dies, return this card to the battlefield transformed under your control attached to target opponent."),
    )
    .with_back_face(restraints)
}
