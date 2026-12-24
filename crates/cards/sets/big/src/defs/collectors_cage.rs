use crate::helpers::*;
use crate::ids::COLLECTORS_CAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Collector's Cage: Hideaway 5 (When this artifact enters, look at the top five cards of your library, exile one face down, then put the rest on the bottom in a random order.)
// {1}, {T}: Put a +1/+1 counter on target creature you control. Then if you control three or more creatures with different powers, you may play the exiled card without paying its mana cost.
pub fn card() -> CardDefinition {
    let exiled = || Objects::ExiledWithThis;
    CardDefinition::artifact(COLLECTORS_CAGE, "Collector's Cage", "{1}{W}")
        .with_ability(Ability::hideaway(5))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    plus_counter(0),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Aggregate {
                                over: Objects::Matching(ObjectFilter::creature().you_control()),
                                what: Aggregate::DistinctPowers,
                            },
                            n: 3,
                        },
                        // Rules 406.3a / 305.9: a land is played, anything
                        // else cast.
                        Effect::if_else(
                            Condition::Matches {
                                what: exiled(),
                                filter: ObjectFilter::in_zone(FilterZone::Exile)
                                    .with(Predicate::TypeFaceUp(vec![CardType::Land])),
                            },
                            Effect::Optional {
                                effect: Box::new(Effect::PlayLand(exiled())),
                            },
                            Effect::CastIfAble {
less: 0,
                                any_mana: false,
                                transformed: false,
                                face_down: false,
                                spell_max_mana_value: None,
                                spells: None,
                                what: exiled(),
                                player: PlayerRef::Controller,
                                free: true,
                                optional: true,
                                exiled_instead_of_graveyard: false,
                                cost: None,
                            },
                        ),
                    ),
                ]),
            )
            .with_text("{1}, {T}: Put a +1/+1 counter on target creature you control. Then if you control three or more creatures with different powers, you may play the exiled card without paying its mana cost."),
        )
}
