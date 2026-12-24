use crate::ids::NECROGEN_COMMUNION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Necrogen Communion: Enchant creature you control
// Enchanted creature has toxic 2. (Players dealt combat damage by it also get two poison counters.)
// When enchanted creature dies, return that card to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        NECROGEN_COMMUNION,
        "Necrogen Communion",
        "{1}{B}",
        ObjectFilter::creature().you_control(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::toxic(2)),
    }))
    .with_ability(
        // Rule 603.10a: a leaves-the-battlefield trigger looks back; the card
        // is found in the graveyard.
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
        .with_text(
            "When enchanted creature dies, return that card to the battlefield under your control.",
        ),
    )
}
