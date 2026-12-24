use crate::helpers::*;
use crate::ids::HOPE_TENDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hope Tender: {1}, {T}: Untap target land.
// {1}, {T}, Exert this creature: Untap two target lands. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOPE_TENDER,
        "Hope Tender",
        "{1}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{1}, {T}: Untap target land."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap, Cost::ExertThis],
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land)),
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .different_from_target(0),
            ],
            Effect::Untap(Objects::EachTarget),
        )
        .with_text("{1}, {T}, Exert this creature: Untap two target lands."),
    )
}
