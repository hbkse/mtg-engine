use crate::helpers::*;
use crate::ids::ELSPETH_KNIGHT_ERRANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elspeth, Knight-Errant: +1: Create a 1/1 white Soldier creature token.
// +1: Target creature gets +3/+3 and gains flying until end of turn.
// −8: You get an emblem with "Artifacts, creatures, enchantments, and lands you control have indestructible."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ELSPETH_KNIGHT_ERRANT,
        "Elspeth, Knight-Errant",
        "{2}{W}{W}",
        "Elspeth",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(token("ala", token_ids::SOLDIER_1_1_WHITE), 1),
        )
        .with_text("+1: Create a 1/1 white Soldier creature token."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 3, 3),
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            ]),
        )
        .with_text("+1: Target creature gets +3/+3 and gains flying until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::Static(StaticAbility::GrantAbility {
                    filter: ObjectFilter::permanent()
                        .any_type(&[
                            CardType::Artifact,
                            CardType::Creature,
                            CardType::Enchantment,
                            CardType::Land,
                        ])
                        .you_control(),
                    ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
                })],
            },
        )
        .with_text("−8: You get an emblem with \"Artifacts, creatures, enchantments, and lands you control have indestructible.\""),
    )
}
