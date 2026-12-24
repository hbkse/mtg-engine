use crate::helpers::*;
use crate::ids::KATAKI_WARS_WAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;

// Kataki, War's Wage: All artifacts have "At the beginning of your upkeep, sacrifice this artifact unless you pay {1}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KATAKI_WARS_WAGE,
        "Kataki, War's Wage",
        "{1}{W}",
        &["Spirit"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().with_type(CardType::Artifact),
        ability: Box::new(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text(
                "At the beginning of your upkeep, sacrifice this artifact unless you pay {1}.",
            ),
        ),
    }))
}
