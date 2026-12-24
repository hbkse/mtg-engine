use crate::helpers::*;
use crate::ids::BRILLIANT_WINGS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Brilliant Wings: Flash
// Enchant creature you control
// Enchanted creature has flying and hexproof.
// Whenever a creature you control enters, you may pay {1}. If you do, attach this Aura to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BRILLIANT_WINGS,
        "Brilliant Wings",
        "{1}{W}",
        creatures_you_control(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Hexproof))
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                // Rule 701.3b: it stays where it is if it can't enchant that
                // creature any more.
                then: Some(Box::new(Effect::Attach {
                    what: Objects::This,
                    to: Objects::Triggering,
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature you control enters, you may pay {1}. If you do, attach this Aura to that creature."),
    )
}
