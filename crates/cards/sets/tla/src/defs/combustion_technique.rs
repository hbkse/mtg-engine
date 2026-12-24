use crate::helpers::*;
use crate::ids::COMBUSTION_TECHNIQUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Combustion Technique: Combustion Technique deals damage equal to 2 plus the number of Lesson cards in your graveyard to target creature. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMBUSTION_TECHNIQUE, "Combustion Technique", "{1}{R}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Plus(Box::new(count(lessons_in_graveyard())), 2),
                },
                exile_instead_of_dying(0),
            ]),
        )
}
