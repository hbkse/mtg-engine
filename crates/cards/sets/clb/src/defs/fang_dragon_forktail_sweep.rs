use crate::helpers::*;
use crate::ids::FANG_DRAGON_FORKTAIL_SWEEP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Fang Dragon: Flying
// // Forktail Sweep: Forktail Sweep deals 1 damage to each creature you don't control. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANG_DRAGON_FORKTAIL_SWEEP,
        "Fang Dragon",
        "{5}{R}{R}",
        &["Dragon"],
        6,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_adventure(
        CardDefinition::sorcery(FANG_DRAGON_FORKTAIL_SWEEP, "Forktail Sweep", "{1}{R}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(opponents_creatures()),
                    amount: Amount::Fixed(1),
                },
            ),
    )
}
