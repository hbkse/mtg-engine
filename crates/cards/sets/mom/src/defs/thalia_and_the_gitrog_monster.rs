use crate::ids::THALIA_AND_THE_GITROG_MONSTER;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Deathtouch, FirstStrike},
    StaticAbility, Trigger,
};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Thalia and The Gitrog Monster: First strike, deathtouch
// You may play an additional land on each of your turns.
// Creatures and nonbasic lands your opponents control enter tapped.
// Whenever Thalia and The Gitrog Monster attacks, sacrifice a creature or land, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THALIA_AND_THE_GITROG_MONSTER,
        "Thalia and The Gitrog Monster",
        "{1}{W}{B}{G}",
        &["Human", "Frog", "Horror"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[FirstStrike, Deathtouch])
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: ObjectFilter::permanent().opponent_controls().any_of(vec![
            ObjectFilter::creature(),
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic),
        ]),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Land])
                        .you_control(),
                    count: Amount::Fixed(1),
                },
                Effect::draw(1),
            ]),
        )
        .with_text("Whenever Thalia and The Gitrog Monster attacks, sacrifice a creature or land, then draw a card."),
    )
}
