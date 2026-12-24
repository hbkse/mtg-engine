use crate::ids::VEIN_RIPPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vein Ripper: Flying
// Ward—Sacrifice a creature.
// Whenever a creature dies, target opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEIN_RIPPER,
        "Vein Ripper",
        "{3}{B}{B}{B}",
        &["Vampire", "Assassin"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward_with(
        ResolutionCost::Sacrifice {
            filter: ObjectFilter::creature(),
        },
        "Sacrifice a creature.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(2),
                },
                Effect::gain_life(2),
            ]),
        )
        .with_text("Whenever a creature dies, target opponent loses 2 life and you gain 2 life."),
    )
}
