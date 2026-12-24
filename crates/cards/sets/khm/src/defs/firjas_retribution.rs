use crate::helpers::*;
use crate::ids::FIRJAS_RETRIBUTION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Firja's Retribution: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create a 4/4 white Angel Warrior creature token with flying and vigilance.
// II — Until end of turn, Angels you control gain "{T}: Destroy target creature with power less than this creature's power."
// III — Angels you control gain double strike until end of turn.
pub fn card() -> CardDefinition {
    let angels = || Objects::Matching(ObjectFilter::permanent().you_control().subtype("Angel"));
    CardDefinition::saga(FIRJAS_RETRIBUTION, "Firja's Retribution", "{1}{W}{W}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(
                    token("khm", token_ids::ANGEL_WARRIOR_4_4_WHITE_FLYING_VIGILANCE),
                    1,
                ),
            )
            .with_text("I — Create a 4/4 white Angel Warrior creature token with flying and vigilance."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::gain_ability(
                    angels(),
                    Ability::activated(
                        vec![Cost::Tap],
                        vec![TargetSpec::object(ObjectFilter::creature().max_power_amount(
                            Amount::Minus(
                                Box::new(Amount::Quantity {
                                    of: Objects::This,
                                    what: Quantity::Power,
                                }),
                                Box::new(Amount::Fixed(1)),
                            ),
                        ))],
                        Effect::Destroy(Objects::Target(0)),
                    )
                    .with_text("{T}: Destroy target creature with power less than this creature's power."),
                ),
            )
            .with_text("II — Until end of turn, Angels you control gain \"{T}: Destroy target creature with power less than this creature's power.\""),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::gain_keyword(angels(), Keyword::DoubleStrike),
            )
            .with_text("III — Angels you control gain double strike until end of turn."),
        )
}
