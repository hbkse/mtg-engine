use crate::helpers::*;
use crate::ids::STORVALD_FROST_GIANT_JARL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Storvald, Frost Giant Jarl: Ward {3}
// Other creatures you control have ward {3}.
// Whenever Storvald enters or attacks, choose one or both —
// • Target creature has base power and toughness 7/7 until end of turn.
// • Target creature has base power and toughness 1/1 until end of turn.
pub fn card() -> CardDefinition {
    // Rule 613.4b.
    let base = |n: i32| {
        (
            vec![TargetSpec::creature()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_base_pt: Some((n, n)),
                    ..Default::default()
                }),
            ),
        )
    };
    CardDefinition::creature(
        STORVALD_FROST_GIANT_JARL,
        "Storvald, Frost Giant Jarl",
        "{4}{G}{W}{U}",
        &["Giant"],
        7,
        7,
    )
    .legendary()
    .with_ability(Ability::ward("{3}", 0))
    .with_ability(have(creatures_you_control().other(), Ability::ward("{3}", 0)))
    .with_ability(
        Ability::triggered_modal_choose(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            None,
            2,
            vec![base(7), base(1)],
        )
        .choosing_at_least(1)
        .with_text("Whenever Storvald enters or attacks, choose one or both —\n• Target creature has base power and toughness 7/7 until end of turn.\n• Target creature has base power and toughness 1/1 until end of turn."),
    )
}
