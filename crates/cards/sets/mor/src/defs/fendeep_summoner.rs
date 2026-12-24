use crate::ids::FENDEEP_SUMMONER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Fendeep Summoner: {T}: Up to two target Swamps each become 3/5 Treefolk Warrior creatures in addition to their other types until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FENDEEP_SUMMONER,
        "Fendeep Summoner",
        "{4}{B}",
        &["Treefolk", "Shaman"],
        3,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Swamp")).up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::until_end_of_turn(
                    Objects::EachTarget,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Treefolk".to_string(), "Warrior".to_string()],
                        ..Default::default()
                    }),
                ),
                Effect::set_base_power_toughness(
                    Objects::EachTarget,
                    Amount::Fixed(3),
                    Amount::Fixed(5),
                    true,
                ),
            ]),
        )
        .with_text("{T}: Up to two target Swamps each become 3/5 Treefolk Warrior creatures in addition to their other types until end of turn."),
    )
}
