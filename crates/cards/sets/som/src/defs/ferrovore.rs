use crate::helpers::*;
use crate::ids::FERROVORE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ferrovore: {R}, Sacrifice an artifact: This creature gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FERROVORE, "Ferrovore", "{2}{R}", &["Beast"], 2, 2).with_ability(
        Ability::activated(
            vec![
                mana("{R}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{R}, Sacrifice an artifact: This creature gets +3/+0 until end of turn."),
    )
}
