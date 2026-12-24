use crate::helpers::*;
use crate::ids::BORG_CUBE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Borg Cube: Affinity for artifact creatures
// Whenever this Spacecraft enters or attacks, assimilate a creature card exiled with it. If you can't, exile up to one target creature. (To assimilate a card, put it onto the battlefield under your control with a +1/+1 counter. It's a Borg artifact creature and loses all other creature types.)
// Station
// 12+ | Artifact creatures you control have flying.
pub fn card() -> CardDefinition {
    let artifact_creatures =
        || creatures_you_control().with(Predicate::Type(vec![CardType::Artifact]));
    let exiled_creature_card = || {
        ObjectFilter::card_in_exile()
            .with_type(CardType::Creature)
            .exiled_with_source()
    };
    CardDefinition::artifact(BORG_CUBE, "Borg Cube", "{5}{W}{B}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(6, 6)
        .with_ability(Ability::Affinity(artifact_creatures()))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::creature().optional()],
                Effect::If {
                    // Rule 701.72b: a creature card exiled with it (rule
                    // 607.2a: by this ability's "exile").
                    condition: Condition::AmountAtLeast {
                        amount: count(exiled_creature_card()),
                        n: 1,
                    },
                    then: Box::new(Effect::seq(vec![
                        Effect::choose_objects(PlayerRef::Controller, exiled_creature_card(), 1).named("chosen"),
                        Effect::assimilate_card(Objects::named("chosen")),
                    ])),
                    otherwise: Some(Box::new(Effect::ExileWithSource(Objects::Target(0)))),
                },
            )
            .with_text("Whenever this Spacecraft enters or attacks, assimilate a creature card exiled with it. If you can't, exile up to one target creature."),
        )
        .with_ability(Ability::station())
        .station_symbol(
            12,
            vec![Ability::grant(artifact_creatures(), Keyword::Flying)],
            true,
        )
}
