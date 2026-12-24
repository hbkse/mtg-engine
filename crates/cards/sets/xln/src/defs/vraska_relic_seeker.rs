use crate::helpers::*;
use crate::ids::VRASKA_RELIC_SEEKER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vraska, Relic Seeker: +2: Create a 2/2 black Pirate creature token with menace.
// −3: Destroy target artifact, creature, or enchantment. Create a Treasure token.
// −10: Target player's life total becomes 1.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        VRASKA_RELIC_SEEKER,
        "Vraska, Relic Seeker",
        "{4}{B}{G}",
        "Vraska",
        6,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::create_tokens(token("xln", token_ids::PIRATE_2_2_BLACK), 1),
        )
        .with_text("+2: Create a 2/2 black Pirate creature token with menace."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Creature,
                CardType::Enchantment,
            ]))],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::create_tokens(token("xln", token_ids::TREASURE), 1),
            ]),
        )
        .with_text(
            "−3: Destroy target artifact, creature, or enchantment. Create a Treasure token.",
        ),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![TargetSpec::player()],
            Effect::SetLifeTotal {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("−10: Target player's life total becomes 1."),
    )
}
