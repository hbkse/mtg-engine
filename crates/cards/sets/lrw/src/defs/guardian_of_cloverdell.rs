use crate::helpers::*;
use crate::ids::GUARDIAN_OF_CLOVERDELL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Guardian of Cloverdell: When this creature enters, create three 1/1 white Kithkin Soldier creature tokens.
// {G}, Sacrifice a Kithkin: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_OF_CLOVERDELL,
        "Guardian of Cloverdell",
        "{5}{G}{G}",
        &["Treefolk", "Shaman"],
        4,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("lrw", token_ids::KITHKIN_SOLDIER),
            3,
        ))
        .with_text(
            "When this creature enters, create three 1/1 white Kithkin Soldier creature tokens.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{G}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Kithkin").you_control()),
            ],
            vec![],
            Effect::gain_life(1),
        )
        .with_text("{G}, Sacrifice a Kithkin: You gain 1 life."),
    )
}
