use crate::ids::PERIMETER_PATROL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Perimeter Patrol: Whenever an artifact you control enters, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PERIMETER_PATROL,
        "Perimeter Patrol",
        "{2}{G}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
            vec![],
            Effect::Pump {
                what: mtg_engine_core::effect::Objects::This,
                power: mtg_engine_core::effect::Amount::Fixed(1),
                toughness: mtg_engine_core::effect::Amount::Fixed(0),
            },
        )
        .with_text(
            "Whenever an artifact you control enters, this creature gets +1/+0 until end of turn.",
        ),
    )
}
