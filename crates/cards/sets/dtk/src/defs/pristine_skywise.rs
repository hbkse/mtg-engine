use crate::helpers::*;
use crate::ids::PRISTINE_SKYWISE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pristine Skywise: Flying
// Whenever you cast a noncreature spell, untap this creature. It gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRISTINE_SKYWISE, "Pristine Skywise", "{4}{W}{U}", &["Dragon"], 6, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::This),
                Effect::ChooseColor,
                Effect::gain_ability(Objects::This, Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color())),
            ]),
        )
        .with_text("Whenever you cast a noncreature spell, untap this creature. It gains protection from the color of your choice until end of turn."),
    )
}
