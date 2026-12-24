use crate::helpers::*;
use crate::ids::TWISTED_EMBRACE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Twisted Embrace: Enchant artifact or creature you control
// When this Aura enters, destroy target creature or planeswalker an opponent controls.
// As long as enchanted permanent is a creature, it gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TWISTED_EMBRACE,
        "Twisted Embrace",
        "{2}{B}{B}",
        artifact_or_creature().you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                creature_or_planeswalker().opponent_controls(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "When this Aura enters, destroy target creature or planeswalker an opponent controls.",
        ),
    )
    .with_ability(Ability::anthem(
        ObjectFilter::attached().with_type(CardType::Creature),
        1,
        1,
    ))
}
