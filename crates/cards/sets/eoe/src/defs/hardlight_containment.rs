use crate::helpers::*;
use crate::ids::HARDLIGHT_CONTAINMENT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hardlight Containment: Enchant artifact you control
// When this Aura enters, exile target creature an opponent controls until this Aura leaves the battlefield.
// Enchanted permanent has ward {1}.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HARDLIGHT_CONTAINMENT,
        "Hardlight Containment",
        "{W}",
        ObjectFilter::permanent().with_type(Artifact).you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this Aura enters, exile target creature an opponent controls until this Aura leaves the battlefield."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ward("{1}", 0)),
    }))
}
