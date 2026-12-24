use crate::ids::OTEPEC_HUNTMASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Otepec Huntmaster: Dinosaur spells you cast cost {1} less to cast.
// {T}: Target Dinosaur gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OTEPEC_HUNTMASTER,
        "Otepec Huntmaster",
        "{1}{R}",
        &["Human", "Shaman"],
        1,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::cost_reduction_mana(
        ObjectFilter::spell().subtype("Dinosaur"),
        "{1}",
    )))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Dinosaur"),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        )
        .with_text("{T}: Target Dinosaur gains haste until end of turn."),
    )
}
