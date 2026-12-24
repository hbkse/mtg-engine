use crate::ids::GNATHOSAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gnathosaur: Sacrifice an artifact: This creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GNATHOSAUR, "Gnathosaur", "{4}{R}{R}", &["Dinosaur"], 5, 4)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            )
            .with_text("Sacrifice an artifact: This creature gains trample until end of turn."),
        )
}
