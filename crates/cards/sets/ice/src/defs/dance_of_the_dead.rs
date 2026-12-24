use crate::helpers::*;
use crate::ids::DANCE_OF_THE_DEAD;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

fn enchantable() -> ObjectFilter {
    ObjectFilter::card_in_graveyard().with_type(CardType::Creature)
}

// Dance of the Dead: Enchant creature card in a graveyard
// When this Aura enters, if it's on the battlefield, it loses "enchant creature card in a graveyard" and gains "enchant creature put onto the battlefield with this Aura." Put enchanted creature card onto the battlefield tapped under your control and attach this Aura to it. When this Aura leaves the battlefield, that creature's controller sacrifices it.
// Enchanted creature gets +1/+1 and doesn't untap during its controller's untap step.
// At the beginning of the upkeep of enchanted creature's controller, that player may pay {1}{B}. If the player does, untap that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DANCE_OF_THE_DEAD,
        "Dance of the Dead",
        "{1}{B}",
        enchantable(),
    )
    .with_ability(
        Ability::when_enters(reanimate_enchanting(
            Objects::Attached,
            true,
            CharacteristicChanges {
                lose_abilities: vec![Ability::Enchant(enchantable())],
                ..Default::default()
            },
        ))
        .with_text("When this Aura enters, if it's on the battlefield, it loses \"enchant creature card in a graveyard\" and gains \"enchant creature put onto the battlefield with this Aura.\" Put enchanted creature card onto the battlefield tapped under your control and attach this Aura to it. When this Aura leaves the battlefield, that creature's controller sacrifices it."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::StepBegan)
                    .with(EventPredicate::Step(Step::Upkeep))
                    .with(EventPredicate::PlayerIs(PlayerRef::ControllerOfAttached)),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Triggering,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Untap(Objects::Triggering))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of the upkeep of enchanted creature's controller, that player may pay {1}{B}. If the player does, untap that creature."),
    )
}
