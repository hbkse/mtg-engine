use crate::helpers::*;
use crate::ids::SHAO_JUN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shao Jun: Leap Strike — During your turn, Shao Jun has flying and first strike.
// Rope Dart — Tap two untapped artifacts you control: Shao Jun deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    let has_during_your_turn = |keyword: Keyword| {
        self_static(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::creature(SHAO_JUN, "Shao Jun", "{1}{U}{R}", &["Human", "Assassin"], 3, 3)
        .legendary()
        .with_ability(has_during_your_turn(Keyword::Flying))
        .with_ability(has_during_your_turn(Keyword::FirstStrike))
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .tapped(false)
                        .you_control(),
                    2,
                )],
                vec![],
                damage_each_opponent(1),
            )
            .with_text("Rope Dart — Tap two untapped artifacts you control: Shao Jun deals 1 damage to each opponent."),
        )
}
