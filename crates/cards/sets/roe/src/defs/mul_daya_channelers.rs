use crate::helpers::*;
use crate::ids::MUL_DAYA_CHANNELERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mul Daya Channelers: Play with the top card of your library revealed.
// As long as the top card of your library is a creature card, this creature gets +3/+3.
// As long as the top card of your library is a land card, this creature has "{T}: Add two mana of any one color."
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        MUL_DAYA_CHANNELERS,
        "Mul Daya Channelers",
        "{1}{G}{G}",
        &["Elf", "Druid", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::PlayWithTopCardRevealed))
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: top(),
            filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: top(),
            filter: ObjectFilter::card_in_library().with_type(CardType::Land),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(mana_ability(
                vec![Cost::Tap],
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 2,
                }),
            )),
        },
    ))
}
