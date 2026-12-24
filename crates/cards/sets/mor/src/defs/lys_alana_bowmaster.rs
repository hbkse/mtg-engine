use crate::ids::LYS_ALANA_BOWMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lys Alana Bowmaster: Reach
// Whenever you cast an Elf spell, you may have this creature deal 2 damage to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LYS_ALANA_BOWMASTER,
        "Lys Alana Bowmaster",
        "{2}{G}",
        &["Elf", "Archer"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        // A required target; the damage is chosen on resolution.
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Elf")),
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::Optional {
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(2),
                }),
            },
        )
        .with_text("Whenever you cast an Elf spell, you may have this creature deal 2 damage to target creature with flying."),
    )
}
