use crate::helpers::*;
use crate::ids::VASTWOOD_ANIMIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Vastwood Animist: {T}: Target land you control becomes an X/X Elemental creature until end of turn, where X is the number of Allies you control. It's still a land.
pub fn card() -> CardDefinition {
    let allies = || count(ObjectFilter::creature().you_control().subtype("Ally"));
    CardDefinition::creature(VASTWOOD_ANIMIST, "Vastwood Animist", "{2}{G}", &["Elf", "Shaman", "Ally"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Elemental".to_string()],
                    set_base_pt_amounts: Some((allies(), allies())),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
        .with_text("{T}: Target land you control becomes an X/X Elemental creature until end of turn, where X is the number of Allies you control. It's still a land."),
    )
}
