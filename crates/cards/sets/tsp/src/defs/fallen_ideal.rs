use crate::helpers::*;
use crate::ids::FALLEN_IDEAL;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Fallen Ideal: Enchant creature
// Enchanted creature has flying and "Sacrifice a creature: This creature gets +2/+1 until end of turn."
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FALLEN_IDEAL,
        "Fallen Ideal",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        // The creature's controller activates it: "a creature" is one they
        // control.
        ability: Box::new(
            Ability::activated(
                vec![Cost::SacrificeMatching(creatures_you_control())],
                vec![],
                Effect::pump_self(2, 1),
            )
            .with_text("Sacrifice a creature: This creature gets +2/+1 until end of turn."),
        ),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::attached_self(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When this Aura is put into a graveyard from the battlefield, return it to its owner's hand."),
    )
}
