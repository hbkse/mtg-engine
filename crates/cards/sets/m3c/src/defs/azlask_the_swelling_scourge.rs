use crate::helpers::*;
use crate::ids::AZLASK_THE_SWELLING_SCOURGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Azlask, the Swelling Scourge: Whenever Azlask or another colorless creature you control dies, you get an experience counter.
// {W}{U}{B}{R}{G}: Creatures you control get +X/+X until end of turn, where X is the number of experience counters you have. Scions and Spawns you control gain indestructible and annihilator 1 until end of turn.
pub fn card() -> CardDefinition {
    let experience = || Amount::PlayerCounters(PlayerRef::Controller, named("experience"));
    // Several subtypes: at least one of them. Any permanent, creature or not.
    let scions_and_spawns = || {
        Objects::Matching(
            ObjectFilter::permanent()
                .subtype("Scion")
                .subtype("Spawn")
                .you_control(),
        )
    };
    CardDefinition::creature(
        AZLASK_THE_SWELLING_SCOURGE,
        "Azlask, the Swelling Scourge",
        "{3}",
        &["Eldrazi"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Azlask itself whatever its color, another creature only if
            // it's colorless.
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control().colorless().other(),
            ])),
            vec![],
            Effect::player_counters(PlayerRef::Controller, named("experience"), 1),
        )
        .with_text("Whenever Azlask or another colorless creature you control dies, you get an experience counter."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}{U}{B}{R}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: experience(),
                    toughness: experience(),
                },
                Effect::gain_keyword(scions_and_spawns(), Keyword::Indestructible),
                Effect::gain_ability(scions_and_spawns(), Ability::annihilator(1)),
            ]),
        )
        .with_text("{W}{U}{B}{R}{G}: Creatures you control get +X/+X until end of turn, where X is the number of experience counters you have. Scions and Spawns you control gain indestructible and annihilator 1 until end of turn."),
    )
}
