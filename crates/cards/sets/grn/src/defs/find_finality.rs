use crate::helpers::*;
use crate::ids::FIND_FINALITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Find // Finality
// Find ({B/G}{B/G}, Sorcery): Return up to two target creature cards from your graveyard to your hand.
// Finality ({4}{B}{G}, Sorcery): You may put two +1/+1 counters on a creature you control. Then all creatures get -4/-4 until end of turn.
pub fn card() -> CardDefinition {
    let id = FIND_FINALITY;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Find", "{B/G}{B/G}").spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard()).up_to(Amount::Fixed(2))],
            Effect::ReturnToHand(Objects::EachTarget),
        ),
        CardDefinition::sorcery(id, "Finality", "{4}{B}{G}").spell(
            vec![],
            Effect::seq(vec![
                // Not targeted: chosen as it resolves, and optional.
                Effect::when(
                    control_at_least(creatures_you_control(), 1),
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::choose_objects(
                                PlayerRef::Controller,
                                creatures_you_control(),
                                1,
                            )
                            .named("chosen"),
                            put_counters(Objects::named("chosen"), CounterKind::PlusOnePlusOne, 2),
                        ])),
                    },
                ),
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature()),
                    power: Amount::Fixed(-4),
                    toughness: Amount::Fixed(-4),
                },
            ]),
        ),
    )
}
