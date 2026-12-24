use crate::helpers::*;
use crate::ids::KAMAHL_FIST_OF_KROSA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Kamahl, Fist of Krosa: {G}: Target land becomes a 1/1 creature until end of turn. It's still a land.
// {2}{G}{G}{G}: Creatures you control get +3/+3 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMAHL_FIST_OF_KROSA,
        "Kamahl, Fist of Krosa",
        "{4}{G}{G}",
        &["Human", "Druid"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt: Some((1, 1)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{G}: Target land becomes a 1/1 creature until end of turn. It's still a land."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}{G}{G}")],
            vec![],
            pump_and_grant(
                Objects::Matching(creatures_you_control()),
                3,
                3,
                Keyword::Trample,
            ),
        )
        .with_text(
            "{2}{G}{G}{G}: Creatures you control get +3/+3 and gain trample until end of turn.",
        ),
    )
}
