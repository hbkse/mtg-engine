use crate::helpers::*;
use crate::ids::SUMMONERS_SENDING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Summoner's Sending: At the beginning of your end step, you may exile target creature card from a graveyard. If you do, create a 1/1 white Spirit creature token with flying. Put a +1/+1 counter on it if the exiled card's mana value is 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SUMMONERS_SENDING, "Summoner's Sending", "{1}{W}").with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Aggregate {
                                over: Objects::named("exiled"),
                                what: Aggregate::Count,
                            },
                            n: 1,
                        },
                        Effect::create_tokens(token("fic", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
                    )
                    .named("created"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("exiled"),
                            filter: ObjectFilter::in_zone(FilterZone::Any).min_mana_value(4),
                        },
                        plus_one_counter_on(Objects::named("created")),
                    ),
                ])),
            },
        )
        .with_text("At the beginning of your end step, you may exile target creature card from a graveyard. If you do, create a 1/1 white Spirit creature token with flying. Put a +1/+1 counter on it if the exiled card's mana value is 4 or greater."),
    )
}
