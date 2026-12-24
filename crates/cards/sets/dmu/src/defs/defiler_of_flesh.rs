use crate::helpers::*;
use crate::ids::DEFILER_OF_FLESH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Defiler of Flesh: Menace
// As an additional cost to cast black permanent spells, you may pay 2 life. Those spells cost {B} less to cast if you paid life this way. This effect reduces only the amount of black mana you pay.
// Whenever you cast a black permanent spell, target creature you control gets +1/+1 and gains menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFILER_OF_FLESH,
        "Defiler of Flesh",
        "{2}{B}{B}",
        &["Phyrexian", "Horror"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(defiler_life_cost(Color::Black, "{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, permanent_spell_of(Color::Black)),
            vec![TargetSpec::creature().you_control()],
            pump_and_grant(0, 1, 1, Keyword::Menace),
        )
        .with_text("Whenever you cast a black permanent spell, target creature you control gets +1/+1 and gains menace until end of turn."),
    )
}
