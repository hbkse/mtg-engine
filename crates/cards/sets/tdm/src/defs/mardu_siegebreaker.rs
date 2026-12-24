use crate::ids::MARDU_SIEGEBREAKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Mardu Siegebreaker: Deathtouch, haste
// When this creature enters, exile up to one other target creature you control until this creature leaves the battlefield.
// Whenever this creature attacks, for each opponent, create a tapped token that's a copy of the exiled card attacking that opponent. At the beginning of your next end step, sacrifice those tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARDU_SIEGEBREAKER,
        "Mardu Siegebreaker",
        "{1}{R}{W}{B}",
        &["Human", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Deathtouch, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control().other().optional()],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this creature enters, exile up to one other target creature you control until this creature leaves the battlefield."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::CreateTokenCopies {
                    attached_to: None,
                    of: Objects::ExiledWithThis,
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: true,
}.named("created"),
                Effect::PutIntoCombatAttackingPlayer {
                    what: Objects::named("created"),
                    player: PlayerRef::EachOpponent,
                },
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::step_begins(Step::End, Who::You))),
                    Effect::sacrifice(Objects::named("created")),
                ),
            ]),
        )
        .with_text("Whenever this creature attacks, for each opponent, create a tapped token that's a copy of the exiled card attacking that opponent. At the beginning of your next end step, sacrifice those tokens."),
    )
}
