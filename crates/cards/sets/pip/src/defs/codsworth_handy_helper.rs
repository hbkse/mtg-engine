use crate::helpers::*;
use crate::ids::CODSWORTH_HANDY_HELPER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Codsworth, Handy Helper: Commanders you control have ward {2}.
// {T}: Add {W}{W}. Spend this mana only to cast Aura and/or Equipment spells.
// {T}: Attach target Aura or Equipment you control to target creature you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let aura_or_equipment = |filter: ObjectFilter| filter.subtype("Aura").subtype("Equipment");
    CardDefinition::creature(CODSWORTH_HANDY_HELPER, "Codsworth, Handy Helper", "{2}{W}", &["Robot"], 2, 3)
        .also_type(CardType::Artifact)
        .legendary()
        // Rule 903.3: only a Commander game has commanders.
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent().commander().you_control(),
            ability: Box::new(Ability::ward("{2}", 0)),
        }))
        // Rule 106.6: spells only, not their abilities (equip).
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::White; 2]),
            restriction: Some(ManaRestriction {
                spells: Some(aura_or_equipment(ObjectFilter::spell())),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![
                    TargetSpec::object(aura_or_equipment(ObjectFilter::permanent()).you_control()),
                    TargetSpec::creature().you_control().separate_word(),
                ],
                Effect::Attach {
                    what: Objects::Target(0),
                    to: Objects::Target(1),
                },
            )
            .activate_only_as_sorcery()
            .with_text("{T}: Attach target Aura or Equipment you control to target creature you control. Activate only as a sorcery."),
        )
}
