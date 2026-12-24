use crate::ids::SCATTERSHOT_ARCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scattershot Archer: {T}: This creature deals 1 damage to each creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCATTERSHOT_ARCHER,
        "Scattershot Archer",
        "{G}",
        &["Elf", "Archer"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{T}: This creature deals 1 damage to each creature with flying."),
    )
}
