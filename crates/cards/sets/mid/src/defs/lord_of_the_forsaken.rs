use crate::helpers::*;
use crate::ids::LORD_OF_THE_FORSAKEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::*;

// Lord of the Forsaken: Flying, trample
// {B}, Sacrifice another creature: Target player mills three cards.
// Pay 1 life: Add {C}. Spend this mana only to cast a spell from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORD_OF_THE_FORSAKEN,
        "Lord of the Forsaken",
        "{4}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
        )
        .with_text("{B}, Sacrifice another creature: Target player mills three cards."),
    )
    .with_ability(Ability::mana_ability(
        vec![Cost::PayLife(1)],
        Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
            restriction: Some(ManaRestriction {
                spells: Some(
                    ObjectFilter::spell()
                        .cast_from(FilterZone::Graveyard)
                        .you_own(),
                ),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
