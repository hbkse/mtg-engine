use crate::ids::MEGATOG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Artifact;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Megatog: Sacrifice an artifact: This creature gets +3/+3 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MEGATOG, "Megatog", "{4}{R}{R}", &["Atog"], 3, 4).with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().with_type(Artifact),
            )],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(3, 3),
                Effect::gain_keyword(Objects::This, Trample),
            ]),
        )
        .with_text(
            "Sacrifice an artifact: This creature gets +3/+3 and gains trample until end of turn.",
        ),
    )
}
