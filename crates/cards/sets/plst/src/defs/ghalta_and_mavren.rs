use crate::helpers::*;
use crate::ids::GHALTA_AND_MAVREN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ghalta and Mavren: Trample
// Whenever you attack, choose one —
// • Create a tapped and attacking X/X green Dinosaur creature token with trample, where X is the greatest power among other attacking creatures.
// • Create X 1/1 white Vampire creature tokens with lifelink, where X is the number of other attacking creatures.
pub fn card() -> CardDefinition {
    let others = || Objects::Matching(ObjectFilter::creature().attacking().other());
    CardDefinition::creature(
        GHALTA_AND_MAVREN,
        "Ghalta and Mavren",
        "{3}{G}{G}{W}{W}",
        &["Dinosaur", "Vampire"],
        12,
        12,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered_modal(
            Trigger::attack(Who::You, 1),
            None,
            vec![
                (
                    vec![],
                    Effect::seq(vec![
                        // Rules 111.4 / 110.5b: the effect defines the token
                        // (its size, computed as it resolves, and trample)
                        // and it enters tapped; 508.4: then attacking, what
                        // its controller chooses.
                        Effect::sized_tokens(
                            token("mom", token_ids::DINOSAUR_X_X_GREEN)
                                .with_keywords(&[Keyword::Trample]),
                            Amount::Fixed(1),
                            Amount::Aggregate {
                                over: others(),
                                what: Aggregate::GreatestPower,
                            },
                        )
                        .tapped().named("created"),
                        Effect::PutIntoCombatAttacking(Objects::named("created")),
                    ]),
                ),
                (
                    vec![],
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("mom", token_ids::VAMPIRE_1_1_WHITE),
                        Amount::Aggregate {
                            over: others(),
                            what: Aggregate::Count,
                        },
                    ),
                ),
            ],
            false,
        )
        .with_text("Whenever you attack, choose one —\n• Create a tapped and attacking X/X green Dinosaur creature token with trample, where X is the greatest power among other attacking creatures.\n• Create X 1/1 white Vampire creature tokens with lifelink, where X is the number of other attacking creatures."),
    )
}
