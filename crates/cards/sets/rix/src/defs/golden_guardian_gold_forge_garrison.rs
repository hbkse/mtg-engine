use crate::helpers::*;
use crate::ids::GOLDEN_GUARDIAN_GOLD_FORGE_GARRISON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Golden Guardian: Defender
// {2}: This creature fights another target creature you control. When this creature dies this turn, return it to the battlefield transformed under your control.
// // Gold-Forge Garrison: (Transforms from Golden Guardian.)
// {T}: Add two mana of any one color.
// {4}, {T}: Create a 4/4 colorless Golem artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLDEN_GUARDIAN_GOLD_FORGE_GARRISON,
        "Golden Guardian",
        "{4}",
        &["Golem"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{2}"))],
            vec![TargetSpec::object(
                ObjectFilter::creature().you_control().other(),
            )],
            Effect::seq(vec![
                Effect::Fight {
                    a: Objects::This,
                    b: Objects::Target(0),
                },
                // Rules 603.7e / 603.10a: "this creature" is the delayed
                // ability's source.
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(
                        ObjectFilter::attached_self(),
                    ))),
                    Effect::put_onto_battlefield_transformed(
                        Objects::Triggering,
                        PlayerRef::Controller,
                        None,
                    ),
                )
                .this_turn(),
            ]),
        )
        .with_text("{2}: This creature fights another target creature you control. When this creature dies this turn, return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::land(GOLDEN_GUARDIAN_GOLD_FORGE_GARRISON, "Gold-Forge Garrison")
            .with_ability(Ability::Activated(ActivatedAbility {
                mana_ability: true,
                ..ActivatedAbility::new(
                    vec![Cost::Tap],
                    vec![],
                    Effect::ProduceMana {
                        mana: ManaProduce::Choice {
                            options: Color::ALL
                                .iter()
                                .map(|c| ManaType::from_color(*c))
                                .collect(),
                            count: 2,
                        },
                        restriction: None,
                        rider: None,
                        persistent: false,
                    },
                )
            }))
            .with_ability(
                Ability::activated(
                    vec![Cost::Mana(cost("{4}")), Cost::Tap],
                    vec![],
                    Effect::create_tokens(token("rix", token_ids::GOLEM_4_4_COLORLESS), 1),
                )
                .with_text("{4}, {T}: Create a 4/4 colorless Golem artifact creature token."),
            ),
    )
}
