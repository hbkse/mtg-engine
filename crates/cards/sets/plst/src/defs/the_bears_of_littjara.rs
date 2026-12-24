use crate::helpers::*;
use crate::ids::THE_BEARS_OF_LITTJARA;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// The Bears of Littjara: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create a 2/2 blue Shapeshifter creature token with changeling.
// II — Any number of target Shapeshifter creatures you control have base power and toughness 4/4.
// III — Choose up to one target creature or planeswalker. Each creature with power 4 or greater you control deals damage equal to its power to that permanent.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_BEARS_OF_LITTJARA, "The Bears of Littjara", "{1}{G}{U}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(token("khm", token_ids::SHAPESHIFTER_2_2_BLUE), 1),
            )
            .with_text("I — Create a 2/2 blue Shapeshifter creature token with changeling."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::object(creatures_you_control().subtype("Shapeshifter")).any_number()],
                Effect::set_base_power_toughness(
                    Objects::EachTarget,
                    Amount::Fixed(4),
                    Amount::Fixed(4),
                    false,
                ),
            )
            .with_text("II — Any number of target Shapeshifter creatures you control have base power and toughness 4/4."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(
                    mtg_engine_core::target::ObjectFilter::creature()
                        .with_type(mtg_engine_core::card::CardType::Planeswalker),
                )
                .optional()],
                Effect::DealDamage {
                    from: Objects::Matching(creatures_you_control().min_power(4)),
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::DamageSource,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("III — Choose up to one target creature or planeswalker. Each creature with power 4 or greater you control deals damage equal to its power to that permanent."),
        )
}
