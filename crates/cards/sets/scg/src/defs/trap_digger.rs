use crate::helpers::*;
use crate::ids::TRAP_DIGGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trap Digger: {2}{W}, {T}: Put a trap counter on target land you control.
// Sacrifice a land with a trap counter on it: This creature deals 3 damage to target attacking creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRAP_DIGGER,
        "Trap Digger",
        "{3}{W}",
        &["Human", "Soldier"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            put_counters(Objects::Target(0), named("trap"), 1),
        )
        .with_text("{2}{W}, {T}: Put a trap counter on target land you control."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .with_counter(named("trap")),
            )],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .attacking()
                    .without_keyword(Keyword::Flying),
            )],
            Effect::damage(3, 0),
        )
        .with_text("Sacrifice a land with a trap counter on it: This creature deals 3 damage to target attacking creature without flying."),
    )
}
