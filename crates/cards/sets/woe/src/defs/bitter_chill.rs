use crate::helpers::*;
use crate::ids::BITTER_CHILL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bitter Chill: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step.
// When this Aura is put into a graveyard from the battlefield, you may pay {1}. If you do, scry 1, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura(BITTER_CHILL, "Bitter Chill", "{1}{U}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::Tap(Objects::Attached),
            )
            .with_text("When this Aura enters, tap enchanted creature."),
        )
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::seq(vec![Effect::scry(1), Effect::draw(1)]))),
                    otherwise: None,
                },
            )
            .with_text("When this Aura is put into a graveyard from the battlefield, you may pay {1}. If you do, scry 1, then draw a card."),
        )
}
