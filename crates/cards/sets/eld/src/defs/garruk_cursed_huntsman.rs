use crate::helpers::*;
use crate::ids::GARRUK_CURSED_HUNTSMAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Garruk, Cursed Huntsman: 0: Create two 2/2 black and green Wolf creature tokens with "When this token dies, put a loyalty counter on each Garruk you control."
// −3: Destroy target creature. Draw a card.
// −6: You get an emblem with "Creatures you control get +3/+3 and have trample."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GARRUK_CURSED_HUNTSMAN,
        "Garruk, Cursed Huntsman",
        "{4}{B}{G}",
        "Garruk",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::create_tokens(token("eld", token_ids::WOLF_2_2_BLACK_GREEN), 2),
        )
        .with_text("0: Create two 2/2 black and green Wolf creature tokens with \"When this token dies, put a loyalty counter on each Garruk you control.\""),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::draw(1)]),
        )
        .with_text("−3: Destroy target creature. Draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![
                    Ability::anthem(creatures_you_control(), 3, 3),
                    Ability::grant(creatures_you_control(), Keyword::Trample),
                ],
            },
        )
        .with_text("−6: You get an emblem with \"Creatures you control get +3/+3 and have trample.\""),
    )
}
