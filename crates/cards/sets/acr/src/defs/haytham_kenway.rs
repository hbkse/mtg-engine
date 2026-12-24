use crate::ids::HAYTHAM_KENWAY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Haytham Kenway: Protection from Assassins
// Other Knights you control get +2/+2 and have protection from Assassins.
// When Haytham Kenway enters, for each opponent, exile up to one target creature that player controls until Haytham Kenway leaves the battlefield.
pub fn card() -> CardDefinition {
    let protection =
        || Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).subtype("Assassin"));
    let other_knights = || {
        ObjectFilter::permanent()
            .subtype("Knight")
            .you_control()
            .other()
    };
    CardDefinition::creature(HAYTHAM_KENWAY, "Haytham Kenway", "{2}{W}{U}", &["Human", "Knight"], 3, 3)
        .legendary()
        .with_ability(protection())
        .with_ability(Ability::anthem(other_knights(), 2, 2))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: other_knights(),
            ability: Box::new(protection()),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::object(ObjectFilter::creature().opponent_controls())
                        .one_per_controller(),
                ],
                Effect::Exile {
                    what: Objects::EachTarget,
                    until_source_leaves: true,
                },
            )
            .with_text("When Haytham Kenway enters, for each opponent, exile up to one target creature that player controls until Haytham Kenway leaves the battlefield."),
        )
}
