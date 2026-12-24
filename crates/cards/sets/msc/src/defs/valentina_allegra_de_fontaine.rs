use crate::helpers::*;
use crate::ids::VALENTINA_ALLEGRA_DE_FONTAINE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Valentina Allegra de Fontaine: Other Villains you control are Heroes in addition to their other types.
// {T}: Target Hero you control connives. Activate only as a sorcery. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALENTINA_ALLEGRA_DE_FONTAINE,
        "Valentina Allegra de Fontaine",
        "{2}{B}",
        &["Human", "Spy", "Villain"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::permanent()
            .subtype("Villain")
            .you_control()
            .other(),
        changes: CharacteristicChanges {
            add_subtypes: strings(&["Hero"]),
            ..Default::default()
        },
    }))
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Hero").you_control(),
            )],
            Effect::connive_objects(Objects::Target(0)),
        )
        .with_text("{T}: Target Hero you control connives. Activate only as a sorcery."),
    )
}
