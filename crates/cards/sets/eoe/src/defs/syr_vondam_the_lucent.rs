use crate::ids::SYR_VONDAM_THE_LUCENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Syr Vondam, the Lucent: Deathtouch, lifelink
// Whenever Syr Vondam enters or attacks, other creatures you control get +1/+0 and gain deathtouch until end of turn.
pub fn card() -> CardDefinition {
    let others = || Objects::Matching(ObjectFilter::creature().you_control().other());
    CardDefinition::creature(
        SYR_VONDAM_THE_LUCENT,
        "Syr Vondam, the Lucent",
        "{2}{W}{B}{B}",
        &["Human", "Knight"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: others(),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::gain_keyword(others(), Keyword::Deathtouch),
            ]),
        )
        .with_text("Whenever Syr Vondam enters or attacks, other creatures you control get +1/+0 and gain deathtouch until end of turn."),
    )
}
