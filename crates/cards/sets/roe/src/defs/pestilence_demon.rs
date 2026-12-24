use crate::helpers::*;
use crate::ids::PESTILENCE_DEMON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pestilence Demon: Flying
// {B}: This creature deals 1 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PESTILENCE_DEMON,
        "Pestilence Demon",
        "{5}{B}{B}{B}",
        &["Demon"],
        7,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            // Rule 120.3: all at once.
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Each(ObjectFilter::creature()), Amount::Fixed(1)),
                    (DamageTo::Players(PlayerRef::EachPlayer), Amount::Fixed(1)),
                ],
            ),
        )
        .with_text("{B}: This creature deals 1 damage to each creature and each player."),
    )
}
