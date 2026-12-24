use crate::helpers::token;
use crate::ids::HUNTED_BONEBRUTE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Hunted Bonebrute: Menace
// When this creature enters, target opponent creates two 1/1 white Dog creature tokens.
// When this creature dies, each opponent loses 3 life.
// Disguise {1}{B}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNTED_BONEBRUTE,
        "Hunted Bonebrute",
        "{2}{B}",
        &["Skeleton", "Beast"],
        6,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::create_tokens_for(
                PlayerRef::Target(0),
                token("mkm", token_ids::DOG_1_1_WHITE),
                Amount::Fixed(2),
            ),
        )
        .with_text(
            "When this creature enters, target opponent creates two 1/1 white Dog creature tokens.",
        ),
    )
    .with_ability(
        Ability::when_dies(Effect::LoseLife {
            player: PlayerRef::EachOpponent,
            amount: Amount::Fixed(3),
        })
        .with_text("When this creature dies, each opponent loses 3 life."),
    )
    .with_ability(Ability::disguise("{1}{B}"))
}
