use crate::ids::JAVELIN_OF_LIGHTNING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Javelin of Lightning: Flash
// When this Equipment enters, attach it to target creature you control.
// During your turn, equipped creature gets +2/+0 and has first strike.
// Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        JAVELIN_OF_LIGHTNING,
        "Javelin of Lightning",
        "{1}{R}",
        "{4}",
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            Effect::Attach {
                what: Objects::This,
                to: Objects::Target(0),
            },
        )
        .with_text("When this Equipment enters, attach it to target creature you control."),
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
