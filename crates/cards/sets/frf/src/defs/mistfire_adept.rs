use crate::helpers::*;
use crate::ids::MISTFIRE_ADEPT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mistfire Adept: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Whenever you cast a noncreature spell, target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MISTFIRE_ADEPT, "Mistfire Adept", "{3}{U}", &["Human", "Monk"], 3, 3)

    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("Whenever you cast a noncreature spell, target creature gains flying until end of turn."),
    )
}
