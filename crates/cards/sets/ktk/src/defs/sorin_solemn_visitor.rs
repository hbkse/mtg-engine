use crate::helpers::*;
use crate::ids::SORIN_SOLEMN_VISITOR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Sorin, Solemn Visitor: +1: Until your next turn, creatures you control get +1/+0 and gain lifelink.
// −2: Create a 2/2 black Vampire creature token with flying.
// −6: You get an emblem with "At the beginning of each opponent's upkeep, that player sacrifices a creature of their choice."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(SORIN_SOLEMN_VISITOR, "Sorin, Solemn Visitor", "{2}{W}{B}", "Sorin", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
                    Effect::until_end_of_turn(
                        Objects::Matching(creatures_you_control()),
                        ContinuousEffectKind::ModifyPowerToughness { power: 1, toughness: 0 },
                    ),
                    Effect::until_end_of_turn(
                        Objects::Matching(creatures_you_control()),
                        ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(Keyword::Lifelink))),
                    ),
                ]))),
            )
            .with_text("+1: Until your next turn, creatures you control get +1/+0 and gain lifelink."),
        )
        .with_ability(
            Ability::loyalty(-2, vec![], Effect::create_tokens(token("ktk", token_ids::VAMPIRE_2_2_BLACK), 1))
                .with_text("−2: Create a 2/2 black Vampire creature token with flying."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![],
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::triggered(
                        Trigger::step_begins(Step::Upkeep, Who::Opponent),
                        vec![],
                        Effect::PlayerSacrifices {
                            player: PlayerRef::Triggering,
                            filter: ObjectFilter::creature(),
                            count: Amount::Fixed(1),
                        },
                    )
                    .with_text("At the beginning of each opponent's upkeep, that player sacrifices a creature of their choice.")],
                },
            )
            .with_text("−6: You get an emblem with \"At the beginning of each opponent's upkeep, that player sacrifices a creature of their choice.\""),
        )
}
