use crate::helpers::*;
use crate::ids::LOST_MONARCH_OF_IFNIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Lost Monarch of Ifnir: Afflict 3 (Whenever this creature becomes blocked, defending player loses 3 life.)
// Other Zombies you control have afflict 3.
// At the beginning of your second main phase, if a player was dealt combat damage by a Zombie this turn, mill three cards, then you may return a creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOST_MONARCH_OF_IFNIR,
        "Lost Monarch of Ifnir",
        "{3}{B}",
        &["Zombie", "Noble"],
        4,
        4,
    )
    .with_ability(Ability::afflict(3))
    .with_ability(have(
        ObjectFilter::permanent()
            .subtype("Zombie")
            .you_control()
            .other(),
        Ability::afflict(3),
    ))
    .with_ability(
        // Rule 505.1b: the second main phase only, not a later
        // one. Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::On(
                EventFilter::new(EventKind::StepBegan)
                    .with(EventPredicate::Step(Step::PostcombatMain))
                    .by(Who::You)
                    .with(EventPredicate::Nth(1)),
            ),
            Condition::happened_this_turn(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::permanent().subtype("Zombie"))
                    .with(EventPredicate::Combat(true))
                    .by(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: creature_card_in_your_graveyard(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("At the beginning of your second main phase, if a player was dealt combat damage by a Zombie this turn, mill three cards, then you may return a creature card from your graveyard to your hand."),
    )
}
