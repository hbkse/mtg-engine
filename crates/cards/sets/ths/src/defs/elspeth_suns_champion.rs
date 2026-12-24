use crate::helpers::*;
use crate::ids::ELSPETH_SUNS_CHAMPION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Elspeth, Sun's Champion: +1: Create three 1/1 white Soldier creature tokens.
// −3: Destroy all creatures with power 4 or greater.
// −7: You get an emblem with "Creatures you control get +2/+2 and have flying."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ELSPETH_SUNS_CHAMPION,
        "Elspeth, Sun's Champion",
        "{4}{W}{W}",
        "Elspeth",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(token("ths", token_ids::SOLDIER_1_1_WHITE), 3),
        )
        .with_text("+1: Create three 1/1 white Soldier creature tokens."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().min_power(4))),
        )
        .with_text("−3: Destroy all creatures with power 4 or greater."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![
                    Ability::Static(StaticAbility::ModifyPowerToughness {
                        filter: creatures_you_control(),
                        power: Amount::Fixed(2),
                        toughness: Amount::Fixed(2),
                    }),
                    Ability::grant(creatures_you_control(), Keyword::Flying),
                ],
            },
        )
        .with_text(
            "−7: You get an emblem with \"Creatures you control get +2/+2 and have flying.\"",
        ),
    )
}
