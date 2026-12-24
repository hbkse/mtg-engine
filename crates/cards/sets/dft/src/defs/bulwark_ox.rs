use crate::helpers::*;
use crate::ids::BULWARK_OX;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bulwark Ox: Whenever this creature attacks while saddled, put a +1/+1 counter on target creature.
// Sacrifice this creature: Creatures you control with counters on them gain hexproof and indestructible until end of turn.
// Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BULWARK_OX, "Bulwark Ox", "{1}{W}", &["Ox", "Mount"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
                vec![TargetSpec::creature()],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("Whenever this creature attacks while saddled, put a +1/+1 counter on target creature."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    // Rule 611.2c: the set is fixed as the ability resolves.
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control().with_any_counter()),
                        Keyword::Hexproof,
                    ),
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control().with_any_counter()),
                        Keyword::Indestructible,
                    ),
                ]),
            )
            .with_text("Sacrifice this creature: Creatures you control with counters on them gain hexproof and indestructible until end of turn."),
        )
        .with_ability(Ability::saddle(1))
}
