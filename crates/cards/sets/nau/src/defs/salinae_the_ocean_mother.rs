use crate::helpers::*;
use crate::ids::SALINAE_THE_OCEAN_MOTHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Salinae, the Ocean Mother: This spell costs {X} less to cast, where X is your devotion to blue. (Each {U} in the mana costs of permanents you control counts toward your devotion to blue.)
// Trample
// Whenever you cast an artifact or creature spell, copy it, except the copy is a 1/1 Fish creature in addition to its other types. (The copy becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SALINAE_THE_OCEAN_MOTHER, "Salinae, the Ocean Mother", "{6}{U}{U}", &["Whale", "God"], 5, 7)
        .legendary()
        .with_ability(Ability::CostsLessBy(Amount::Devotion(vec![Color::Blue])))
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(
                    ObjectFilter::spell().any_type(&[CardType::Artifact, CardType::Creature]),
                ),
                vec![],
                Effect::copy_spell_same_targets(Objects::Triggering).copy_except(CopyExceptions {
                    power_toughness: Some((1, 1)),
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Fish".to_string()],
                    ..Default::default()
                }),
            )
            .with_text("Whenever you cast an artifact or creature spell, copy it, except the copy is a 1/1 Fish creature in addition to its other types. (The copy becomes a token.)"),
        )
}
