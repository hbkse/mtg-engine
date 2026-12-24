use crate::helpers::*;
use crate::ids::GOBLIN_WAR_WAGON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;

// Goblin War Wagon: This creature doesn't untap during your untap step.
// At the beginning of your upkeep, you may pay {2}. If you do, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_WAR_WAGON,
        "Goblin War Wagon",
        "{4}",
        &["Juggernaut"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Untap(Objects::This))),
                otherwise: None,
            },
        )
        .with_text(
            "At the beginning of your upkeep, you may pay {2}. If you do, untap this creature.",
        ),
    )
}
