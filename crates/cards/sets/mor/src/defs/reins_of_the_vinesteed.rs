use crate::ids::REINS_OF_THE_VINESTEED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, SharedQuality};

// Reins of the Vinesteed: Enchant creature
// Enchanted creature gets +2/+2.
// When enchanted creature dies, you may return this card from your graveyard to the battlefield attached to a creature that shares a creature type with that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        REINS_OF_THE_VINESTEED,
        "Reins of the Vinesteed",
        "{3}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(
        // The creature that died is judged as it last existed (603.10a).
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    // Rules 303.4g / 701.3a: chosen as it returns, a
                    // creature this card could enchant.
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::creature()
                            .shares(
                                SharedQuality::CreatureType,
                                ObjectFilter::permanent()
                                    .with(Predicate::Is(Objects::Triggering)),
                            )
                            .attachable_by_all(Objects::This),
                        1,
                    ).named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: false,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: Some(Objects::named("chosen")),
                    },
                ])),
            },
        )
        .with_text("When enchanted creature dies, you may return this card from your graveyard to the battlefield attached to a creature that shares a creature type with that creature."),
    )
}
