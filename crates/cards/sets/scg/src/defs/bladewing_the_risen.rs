use crate::helpers::*;
use crate::ids::BLADEWING_THE_RISEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bladewing the Risen: Flying
// When Bladewing enters, you may return target Dragon permanent card from your graveyard to the battlefield.
// {B}{R}: Dragon creatures get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADEWING_THE_RISEN,
        "Bladewing the Risen",
        "{3}{B}{B}{R}{R}",
        &["Zombie", "Dragon"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_own()
                    .subtype("Dragon"),
            )],
            may(Effect::put_onto_battlefield(Objects::Target(0))),
        )
        .with_text("When Bladewing enters, you may return target Dragon permanent card from your graveyard to the battlefield."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{R}")],
            vec![],
            Effect::pump(Objects::Matching(creatures_of_type("Dragon")), 1, 1),
        )
        .with_text("{B}{R}: Dragon creatures get +1/+1 until end of turn."),
    )
}
