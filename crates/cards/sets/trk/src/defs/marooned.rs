use crate::helpers::*;
use crate::ids::MAROONED;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Marooned: Enchant artifact or creature
// When this Aura enters, you may pay {3}. If you do, tap enchanted permanent.
// Enchanted permanent doesn't untap during its controller's untap step and can't be beamed up.
pub fn card() -> CardDefinition {
    CardDefinition::aura(MAROONED, "Marooned", "{U}", artifact_or_creature())
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Tap(Objects::Attached))),
                otherwise: None,
            })
            .with_text(
                "When this Aura enters, you may pay {3}. If you do, tap enchanted permanent.",
            ),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::DoesntUntap,
        }))
        // Rule 702.196b.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBeamedUp,
        }))
}
