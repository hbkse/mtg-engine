use crate::helpers::*;
use crate::ids::THOPTER_FOUNDRY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thopter Foundry: {1}, Sacrifice a nontoken artifact: Create a 1/1 blue Thopter artifact creature token with flying. You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THOPTER_FOUNDRY, "Thopter Foundry", "{W/B}{U}").with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .token(false),
                ),
            ],
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("arb", token_ids::THOPTER_1_1_BLUE), 1),
                Effect::gain_life(1),
            ]),
        )
        .with_text("{1}, Sacrifice a nontoken artifact: Create a 1/1 blue Thopter artifact creature token with flying. You gain 1 life."),
    )
}
