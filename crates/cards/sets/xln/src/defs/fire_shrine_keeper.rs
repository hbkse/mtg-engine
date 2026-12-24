use crate::helpers::*;
use crate::ids::FIRE_SHRINE_KEEPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fire Shrine Keeper: Menace
// {7}{R}, {T}, Sacrifice this creature: It deals 3 damage to each of up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_SHRINE_KEEPER,
        "Fire Shrine Keeper",
        "{R}",
        &["Elemental"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::activated(
            vec![mana("{7}{R}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Fixed(3),
            },
        )
        .with_text("{7}{R}, {T}, Sacrifice this creature: It deals 3 damage to each of up to two target creatures."),
    )
}
