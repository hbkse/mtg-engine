use crate::helpers::*;
use crate::ids::PUPPET_MASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Puppet Master: Enchant creature
// When enchanted creature dies, return that card to its owner's hand. If that card is returned to its owner's hand this way, you may pay {U}{U}{U}. If you do, return this card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PUPPET_MASTER,
        "Puppet Master",
        "{U}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Triggering).named("returned"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("returned"),
                        filter: ObjectFilter::card_in_hand().token(false),
                    },
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Mana {
                            mana: cost("{U}{U}{U}"),
                            life: 0,
                        },
                        then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                        otherwise: None,
                    },
                ),
            ]),
        )
        .with_text("When enchanted creature dies, return that card to its owner's hand. If that card is returned to its owner's hand this way, you may pay {U}{U}{U}. If you do, return this card to its owner's hand."),
    )
}
