use crate::ids::FOOLS_DEMISE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fool's Demise: Enchant creature
// When enchanted creature dies, return that card to the battlefield under your control.
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(FOOLS_DEMISE, "Fool's Demise", "{4}{U}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::Triggering,
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("When enchanted creature dies, return that card to the battlefield under your control."),
        )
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
