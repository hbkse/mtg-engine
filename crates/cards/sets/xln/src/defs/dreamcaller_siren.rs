use crate::helpers::*;
use crate::ids::DREAMCALLER_SIREN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dreamcaller Siren: Flash
// Flying
// This creature can block only creatures with flying.
// When this creature enters, if you control another Pirate, tap up to two target nonland permanents.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAMCALLER_SIREN,
        "Dreamcaller Siren",
        "{2}{U}{U}",
        &["Siren", "Pirate"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlockCreatures(
            ObjectFilter::creature().without_keyword(Keyword::Flying),
        ),
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            you_control_one(ObjectFilter::permanent().subtype("Pirate").other().you_control()),
            vec![TargetSpec::object(nonland_permanent()).up_to(Amount::Fixed(2))],
            Effect::Tap(Objects::EachTarget),
        )
        .with_text("When this creature enters, if you control another Pirate, tap up to two target nonland permanents."),
    )
}
