use crate::helpers::*;
use crate::ids::FORETHOUGHT_AMULET;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Forethought Amulet: At the beginning of your upkeep, sacrifice this artifact unless you pay {3}.
// If an instant or sorcery source would deal 3 or more damage to you, it deals 2 damage to you instead.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FORETHOUGHT_AMULET, "Forethought Amulet", "{5}")
        .with_ability(
            // Rule 118.12: "unless you pay".
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{3}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text(
                "At the beginning of your upkeep, sacrifice this artifact unless you pay {3}.",
            ),
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::damage_dealt(
                ObjectFilter::in_zone(FilterZone::Any)
                    .with(Predicate::Type(vec![CardType::Instant, CardType::Sorcery])),
                None,
                Some(Who::You),
            ),
            // 3 or more is more than 2.
            instead: Instead::LowerTo(Amount::Fixed(2)),
        }))
}
