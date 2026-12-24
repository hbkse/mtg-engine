use crate::ids::GNARLING_TARG;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Gnarling Targ: Trample
// Whenever you attack, Klingons and Warriors you control get +2/+0 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    // Rule 611.2c: only those there are as it resolves; any permanents of
    // those types, not only creatures.
    let klingons_and_warriors = || {
        Objects::Matching(
            ObjectFilter::permanent()
                .subtype("Klingon")
                .subtype("Warrior")
                .you_control(),
        )
    };
    CardDefinition::creature(GNARLING_TARG, "Gnarling Targ", "{4}{R}", &["Boar"], 4, 5)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::seq(vec![
                    Effect::until_end_of_turn(
                        klingons_and_warriors(),
                        ContinuousEffectKind::ModifyPowerToughness {
                            power: 2,
                            toughness: 0,
                        },
                    ),
                    Effect::gain_keyword(klingons_and_warriors(), Keyword::Trample),
                ]),
            )
            .with_text("Whenever you attack, Klingons and Warriors you control get +2/+0 and gain trample until end of turn."),
        )
}
