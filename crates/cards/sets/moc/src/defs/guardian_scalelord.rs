use crate::helpers::*;
use crate::ids::GUARDIAN_SCALELORD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Guardian Scalelord: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following abilities until end of turn.)
// Flying
// Whenever this creature attacks, return target nonland permanent card with mana value X or less from your graveyard to the battlefield, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_SCALELORD,
        "Guardian Scalelord",
        "{4}{W}",
        &["Dragon"],
        3,
        4,
    )
    .with_backup(
        1,
        vec![
            Ability::Keyword(Keyword::Flying),
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    nonland_permanent_card_in_your_graveyard()
                        .not_type(CardType::Land)
                        .max_mana_value_amount(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        }),
                )],
                Effect::put_onto_battlefield(Objects::Target(0)),
            )
            .with_text("Whenever this creature attacks, return target nonland permanent card with mana value X or less from your graveyard to the battlefield, where X is this creature's power."),
        ],
    )
}
