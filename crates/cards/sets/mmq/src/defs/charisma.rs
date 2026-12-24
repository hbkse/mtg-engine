use crate::ids::CHARISMA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, Predicate, SourceRelation};

// Charisma: Enchant creature
// Whenever enchanted creature deals damage to a creature, gain control of the other creature for as long as this Aura remains on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CHARISMA,
        "Charisma",
        "{U}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        // "The other creature": damage it deals to itself takes nothing.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::attached())
                    .object(ObjectFilter::creature().with(Predicate::Not(Box::new(
                        Predicate::Source(SourceRelation::EnchantedOrEquipped),
                    )))),
            ),
            vec![],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::SourceRemainsOnBattlefield,
                effect: Box::new(Effect::GainControl {
                    what: Objects::Triggering,
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("Whenever enchanted creature deals damage to a creature, gain control of the other creature for as long as this Aura remains on the battlefield."),
    )
}
