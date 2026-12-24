use crate::ids::NADAAR_SELFLESS_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Nadaar, Selfless Paladin: Vigilance
// Whenever Nadaar enters or attacks, venture into the dungeon. (Enter the first room or advance to the next room.)
// Other creatures you control get +1/+1 as long as you've completed a dungeon.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NADAAR_SELFLESS_PALADIN,
        "Nadaar, Selfless Paladin",
        "{2}{W}",
        &["Dragon", "Knight"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::venture(),
        )
        .with_text("Whenever Nadaar enters or attacks, venture into the dungeon."),
    )
    .with_ability(Ability::as_long_as(
        Condition::completed_dungeon(None),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().you_control().other(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
