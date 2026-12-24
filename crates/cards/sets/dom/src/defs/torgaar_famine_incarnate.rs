use crate::helpers::*;
use crate::ids::TORGAAR_FAMINE_INCARNATE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Torgaar, Famine Incarnate: As an additional cost to cast this spell, you may sacrifice any number of creatures. This spell costs {2} less to cast for each creature sacrificed this way.
// When Torgaar enters, up to one target player's life total becomes half their starting life total, rounded down.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TORGAAR_FAMINE_INCARNATE,
        "Torgaar, Famine Incarnate",
        "{6}{B}{B}",
        &["Avatar"],
        7,
        6,
    )
    .legendary()
    // Rules 601.2b / 601.2f: the sacrifices announced reduce the total cost.
    .with_ability(Ability::AdditionalCost(Cost::sacrifice_any_number(
        creatures_you_control(),
        0,
    )))
    .with_ability(Ability::CostsLessBy(Amount::Scaled(
        Box::new(Amount::Aggregate {
            over: Objects::PaidForCost,
            what: Aggregate::Count,
        }),
        2,
    )))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player().optional()],
            Effect::SetLifeTotal {
                player: PlayerRef::Target(0),
                amount: Amount::Half {
                    of: Box::new(Amount::StartingLife),
                    round_up: false,
                },
            },
        )
        .with_text("When Torgaar enters, up to one target player's life total becomes half their starting life total, rounded down."),
    )
}
