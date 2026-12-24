use crate::helpers::*;
use crate::ids::GLORYBRINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Flying, haste
// You may exert this creature as it attacks. When you do, it deals 4 damage to target non-Dragon creature an opponent controls. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLORYBRINGER,
        "Glorybringer",
        "{3}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![TargetSpec::object(opponents_creature().not_subtype("Dragon"))],
            Effect::damage(4, 0),
        )
        .with_text("When you do, it deals 4 damage to target non-Dragon creature an opponent controls."),
    )
}
