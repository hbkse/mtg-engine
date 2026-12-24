use crate::ids::DEATHGORGE_SCAVENGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deathgorge Scavenger: Whenever this creature enters or attacks, you may exile target card from a graveyard. If a creature card is exiled this way, you gain 2 life. If a noncreature card is exiled this way, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHGORGE_SCAVENGER,
        "Deathgorge Scavenger",
        "{2}{G}",
        &["Dinosaur"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            // "You may [effect] target X": a required target plus Optional.
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::if_else(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Creature),
                        },
                        Effect::gain_life(2),
                        Effect::pump_self(1, 1),
                    ),
                ])),
            },
        )
        .with_text("Whenever this creature enters or attacks, you may exile target card from a graveyard. If a creature card is exiled this way, you gain 2 life. If a noncreature card is exiled this way, this creature gets +1/+1 until end of turn."),
    )
}
