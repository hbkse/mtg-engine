use crate::helpers::*;
use crate::ids::DOOMED_ARTISAN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Doomed Artisan: Sculptures you control can't attack or block.
// At the beginning of your end step, create a colorless Sculpture artifact creature token with "This token's power and toughness are each equal to the number of Sculptures you control."
pub fn card() -> CardDefinition {
    let sculptures_cant = |restriction: Restriction| {
        Ability::Static(StaticAbility::Restriction {
            // Sculpture is a creature type: permanents that have it.
            filter: ObjectFilter::permanent().subtype("Sculpture").you_control(),
            restriction,
        })
    };
    CardDefinition::creature(DOOMED_ARTISAN, "Doomed Artisan", "{2}{W}", &["Human", "Artificer"], 1, 1)
    .with_ability(sculptures_cant(Restriction::CantAttack))
    .with_ability(sculptures_cant(Restriction::CantBlock))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::create_tokens(token("c19", token_ids::SCULPTURE), 1),
        )
        .with_text("At the beginning of your end step, create a colorless Sculpture artifact creature token with \"This token's power and toughness are each equal to the number of Sculptures you control.\""),
    )
}
