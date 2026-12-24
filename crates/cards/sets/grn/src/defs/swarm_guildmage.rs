use crate::helpers::*;
use crate::ids::SWARM_GUILDMAGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Menace};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Swarm Guildmage: {4}{B}, {T}: Creatures you control get +1/+0 and gain menace until end of turn. (They can't be blocked except by two or more creatures.)
// {1}{G}, {T}: You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWARM_GUILDMAGE,
        "Swarm Guildmage",
        "{B}{G}",
        &["Elf", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{B}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                pump_all(
                    creatures_you_control(),
                    mtg_engine_core::effect::Amount::Fixed(1),
                ),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Menace),
            ]),
        )
        .with_text(
            "{4}{B}, {T}: Creatures you control get +1/+0 and gain menace until end of turn.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::Tap],
            vec![],
            Effect::gain_life(2),
        )
        .with_text("{1}{G}, {T}: You gain 2 life."),
    )
}
