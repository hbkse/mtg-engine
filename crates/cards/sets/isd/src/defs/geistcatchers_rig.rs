use crate::ids::GEISTCATCHERS_RIG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Geistcatcher's Rig: When this creature enters, you may have it deal 4 damage to target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GEISTCATCHERS_RIG, "Geistcatcher's Rig", "{6}", &["Construct"], 4, 5)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().with_keyword(Keyword::Flying))],
                Effect::Optional {
                    effect: Box::new(Effect::damage(4, 0)),
                },
            )
            .with_text("When this creature enters, you may have it deal 4 damage to target creature with flying."),
        )
}
