use crate::ids::HERONS_GRACE_CHAMPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Heron's Grace Champion: Flash
// Lifelink
// When this creature enters, other Humans you control get +1/+1 and gain lifelink until end of turn.
pub fn card() -> CardDefinition {
    let other_humans = || {
        Objects::Matching(
            ObjectFilter::permanent()
                .subtype("Human")
                .you_control()
                .other(),
        )
    };
    CardDefinition::creature(
        HERONS_GRACE_CHAMPION,
        "Heron's Grace Champion",
        "{2}{G}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Lifelink])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Pump {
                what: other_humans(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
            Effect::gain_keyword(other_humans(), Keyword::Lifelink),
        ]))
        .with_text("When this creature enters, other Humans you control get +1/+1 and gain lifelink until end of turn."),
    )
}
