use crate::helpers::*;
use crate::ids::GRIST_THE_HUNGER_TIDE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Grist, the Hunger Tide: As long as Grist isn't on the battlefield, it's a 1/1 Insect creature in addition to its other types.
// +1: Create a 1/1 black and green Insect creature token, then mill a card. If an Insect card was milled this way, put a loyalty counter on Grist and repeat this process.
// −2: You may sacrifice a creature. When you do, destroy target creature or planeswalker.
// −5: Each opponent loses life equal to the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GRIST_THE_HUNGER_TIDE,
        "Grist, the Hunger Tide",
        "{1}{B}{G}",
        "Grist",
        3,
    )
    .legendary()
    .with_ability(
        Ability::while_not_on_the_battlefield(CharacteristicChanges {
            add_types: vec![CardType::Creature],
            add_subtypes: vec!["Insect".into()],
            set_base_pt: Some((1, 1)),
            ..Default::default()
        }),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            // Rule 608.2c: the whole process, token included, again.
            Effect::Process(Box::new(Effect::seq(vec![
                Effect::create_tokens(token("mh2", token_ids::INSECT_1_1_BLACK_GREEN), 1),
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                }
                .named("milled"),
                Effect::when(
                    // Rule 701.17d: any of them, if several were milled.
                    one_exists(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .among(Objects::named("milled"))
                            .subtype("Insect"),
                    ),
                    Effect::seq(vec![
                        Effect::PutCounters {
                            on: Objects::This,
                            counter: CounterKind::Loyalty,
                            count: Amount::Fixed(1),
                        },
                        Effect::RepeatProcess,
                    ]),
                ),
            ]))),
        )
        .with_text("+1: Create a 1/1 black and green Insect creature token, then mill a card. If an Insect card was milled this way, put a loyalty counter on Grist and repeat this process."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature(),
                },
                // Rule 603.12: "when you do".
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature_or_planeswalker()],
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                })),
                otherwise: None,
            },
        )
        .with_text("−2: You may sacrifice a creature. When you do, destroy target creature or planeswalker."),
    )
    .with_ability(
        Ability::loyalty(
            -5,
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: count(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .you_own(),
                ),
            },
        )
        .with_text("−5: Each opponent loses life equal to the number of creature cards in your graveyard."),
    )
}
