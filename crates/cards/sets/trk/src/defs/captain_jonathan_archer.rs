use crate::helpers::*;
use crate::ids::CAPTAIN_JONATHAN_ARCHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Captain Jonathan Archer: When Captain Archer enters, create Porthos, a legendary 1/1 green Dog creature token.
// Federation — {G}, {T}: Target creature you control gets +X/+X until end of turn, where X is the number of creature types among non-Borg creatures you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let x = || Amount::Aggregate {
        over: Objects::Matching(creatures_you_control().not_subtype("Borg")),
        what: Aggregate::DistinctSubtypes(CardType::Creature),
    };
    CardDefinition::creature(
        CAPTAIN_JONATHAN_ARCHER,
        "Captain Jonathan Archer",
        "{2}{G}",
        &["Human", "Officer"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("trk", token_ids::PORTHOS), 1))
            .with_text("When Captain Archer enters, create Porthos, a legendary 1/1 green Dog creature token."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::Pump {
                what: Objects::Target(0),
                power: x(),
                toughness: x(),
            },
        )
        .with_text("Federation — {G}, {T}: Target creature you control gets +X/+X until end of turn, where X is the number of creature types among non-Borg creatures you control. Activate only as a sorcery."),
    )
}
