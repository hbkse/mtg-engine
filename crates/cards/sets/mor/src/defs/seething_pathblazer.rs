use crate::ids::SEETHING_PATHBLAZER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Seething Pathblazer: Sacrifice an Elemental: This creature gets +2/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEETHING_PATHBLAZER, "Seething Pathblazer", "{2}{R}", &["Elemental", "Warrior"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().subtype("Elemental").you_control(),
                )],
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::This,
                        power: Amount::Fixed(2),
                        toughness: Amount::Fixed(0),
                    },
                    Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
                ]),
            )
            .with_text("Sacrifice an Elemental: This creature gets +2/+0 and gains first strike until end of turn."),
        )
}
