use crate::helpers::*;
use crate::ids::EZURI_RENEGADE_LEADER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ezuri, Renegade Leader: {G}: Regenerate another target Elf.
// {2}{G}{G}{G}: Elf creatures you control get +3/+3 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    // Rule 611.2c: the Elves as the ability resolves.
    let elves = || Objects::Matching(creatures_you_control().subtype("Elf"));
    CardDefinition::creature(
        EZURI_RENEGADE_LEADER,
        "Ezuri, Renegade Leader",
        "{1}{G}{G}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Elf").other(),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{G}: Regenerate another target Elf."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}{G}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: elves(),
                    power: Amount::Fixed(3),
                    toughness: Amount::Fixed(3),
                },
                Effect::gain_keyword(elves(), Keyword::Trample),
            ]),
        )
        .with_text(
            "{2}{G}{G}{G}: Elf creatures you control get +3/+3 and gain trample until end of turn.",
        ),
    )
}
