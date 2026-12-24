use crate::ids::ABDUCTION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Abduction: Enchant creature
// When this Aura enters, untap enchanted creature.
// You control enchanted creature.
// When enchanted creature dies, return that card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(ABDUCTION, "Abduction", "{2}{U}{U}", ObjectFilter::creature())
        .with_ability(
            Ability::when_enters(Effect::Untap(Objects::Attached))
                .with_text("When this Aura enters, untap enchanted creature."),
        )
        .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::Triggering,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("When enchanted creature dies, return that card to the battlefield under its owner's control."),
        )
}
