use crate::helpers::*;
use crate::ids::ELVISH_BRANCHBENDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Elvish Branchbender: {T}: Until end of turn, target Forest becomes an X/X Treefolk creature in addition to its other types, where X is the number of Elves you control.
pub fn card() -> CardDefinition {
    let elves = || count(ObjectFilter::permanent().subtype("Elf").you_control());
    CardDefinition::creature(
        ELVISH_BRANCHBENDER,
        "Elvish Branchbender",
        "{2}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Forest"))],
            // Rule 611.2c: X as it resolves.
            Effect::seq(vec![
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Treefolk".to_string()],
                        ..Default::default()
                    }),
                ),
                Effect::set_base_power_toughness(Objects::Target(0), elves(), elves(), true),
            ]),
        )
        .with_text("{T}: Until end of turn, target Forest becomes an X/X Treefolk creature in addition to its other types, where X is the number of Elves you control."),
    )
}
