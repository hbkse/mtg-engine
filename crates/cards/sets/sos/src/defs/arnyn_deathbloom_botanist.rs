use crate::ids::ARNYN_DEATHBLOOM_BOTANIST;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arnyn, Deathbloom Botanist: Deathtouch
// Whenever a creature you control with power or toughness 1 or less dies, target opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARNYN_DEATHBLOOM_BOTANIST,
        "Arnyn, Deathbloom Botanist",
        "{2}{B}",
        &["Vampire", "Druid"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().you_control().any_of(vec![
                ObjectFilter::creature().max_power(1),
                ObjectFilter::creature().max_toughness(1),
            ])),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(2),
                },
                Effect::gain_life(2),
            ]),
        )
        .with_text("Whenever a creature you control with power or toughness 1 or less dies, target opponent loses 2 life and you gain 2 life."),
    )
}
