use crate::ids::AMETHYST_DRAGON_EXPLOSIVE_CRYSTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Amethyst Dragon: Flying, haste
// // Explosive Crystal: Explosive Crystal deals 4 damage divided as you choose among any number of targets. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMETHYST_DRAGON_EXPLOSIVE_CRYSTAL,
        "Amethyst Dragon",
        "{4}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_adventure(
        CardDefinition::sorcery(
            AMETHYST_DRAGON_EXPLOSIVE_CRYSTAL,
            "Explosive Crystal",
            "{4}{R}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            // Rule 601.2d: the division is announced with the targets.
            vec![TargetSpec::any_target().divided(4)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        ),
    )
}
