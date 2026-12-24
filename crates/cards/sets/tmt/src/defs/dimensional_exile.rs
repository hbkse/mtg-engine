use crate::ids::DIMENSIONAL_EXILE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dimensional Exile: Enchant basic land you control
// When this Aura enters, exile target creature an opponent controls until this Aura leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DIMENSIONAL_EXILE,
        "Dimensional Exile",
        "{1}{W}",
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .supertype(Supertype::Basic)
            .you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this Aura enters, exile target creature an opponent controls until this Aura leaves the battlefield."),
    )
}
