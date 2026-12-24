use crate::helpers::*;
use crate::ids::VILDIN_PACK_OUTCAST_DRONEPACK_KINDRED;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vildin-Pack Outcast: Trample
// {R}: This creature gets +1/-1 until end of turn.
// {5}{R}{R}: Transform this creature.
// // Dronepack Kindred: Trample
// {1}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILDIN_PACK_OUTCAST_DRONEPACK_KINDRED,
        "Vildin-Pack Outcast",
        "{4}{R}",
        &["Werewolf", "Horror"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, -1))
            .with_text("{R}: This creature gets +1/-1 until end of turn."),
    )
    .with_ability(transform_this_creature("{5}{R}{R}"))
    .with_back_face(
        CardDefinition::creature(
            VILDIN_PACK_OUTCAST_DRONEPACK_KINDRED,
            "Dronepack Kindred",
            "",
            &["Eldrazi", "Werewolf"],
            5,
            7,
        )
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(1, 0))
                .with_text("{1}: This creature gets +1/+0 until end of turn."),
        ),
    )
}
