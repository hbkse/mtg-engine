use crate::ids::TIBOR_AND_LUMIA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tibor and Lumia: Whenever you cast a blue spell, target creature gains flying until end of turn.
// Whenever you cast a red spell, Tibor and Lumia deals 1 damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIBOR_AND_LUMIA,
        "Tibor and Lumia",
        "{2}{U}{R}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Blue)),
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("Whenever you cast a blue spell, target creature gains flying until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Red)),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you cast a red spell, Tibor and Lumia deals 1 damage to each creature without flying."),
    )
}
