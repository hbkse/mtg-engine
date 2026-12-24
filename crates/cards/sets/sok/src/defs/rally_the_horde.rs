use crate::helpers::*;
use crate::ids::RALLY_THE_HORDE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Aggregate;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Rally the Horde: Exile the top card of your library. Exile the top card of your library. Exile the top card of your library. If the last card exiled isn't a land card, repeat this process. Create a 1/1 red Warrior creature token for each nonland card exiled this way.
pub fn card() -> CardDefinition {
    let exile_one = || {
        Effect::exile(Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(Amount::Fixed(1)),
        })
    };
    CardDefinition::sorcery(RALLY_THE_HORDE, "Rally the Horde", "{5}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::RepeatWhile {
                effect: Box::new(Effect::seq(vec![
                    exile_one().joining("exiled"),
                    exile_one().joining("exiled"),
                    exile_one().named("last"),
                    Effect::call(
                        "exiled",
                        Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                            ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("exiled")),
                            ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("last")),
                        ])),
                    ),
                ])),
                // With no card left there's no last card exiled, so nothing to repeat for.
                condition: Condition::Matches {
                    what: Objects::named("last"),
                    filter: ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                },
            },
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("sok", token_ids::WARRIOR_1_1_RED),
                Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .among(Objects::named("exiled"))
                            .not_type(CardType::Land),
                    ),
                    what: Aggregate::Count,
                },
            ),
        ]),
    )
}
