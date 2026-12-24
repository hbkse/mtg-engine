use crate::ids::CLAMMY_PROWLER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Clammy Prowler: Whenever this creature attacks, another target attacking creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLAMMY_PROWLER,
        "Clammy Prowler",
        "{3}{U}",
        &["Horror"],
        2,
        5,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().other(),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("Whenever this creature attacks, another target attacking creature can't be blocked this turn."),
    )
}
