use crate::helpers::*;
use crate::ids::ALLOSAURUS_RIDER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::ObjectFilter;

// Allosaurus Rider: You may exile two green cards from your hand rather than pay this spell's mana cost.
// Allosaurus Rider's power and toughness are each equal to 1 plus the number of lands you control.
pub fn card() -> CardDefinition {
    let green_card = || Cost::ExileMatching(ObjectFilter::card_in_hand().color(Color::Green));
    let size = || {
        Amount::Plus(
            Box::new(count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )),
            1,
        )
    };
    CardDefinition::creature(
        ALLOSAURUS_RIDER,
        "Allosaurus Rider",
        "{5}{G}{G}",
        &["Elf", "Warrior"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 118.9: an alternative cost.
    .with_ability(Ability::AlternativeCost {
        cost: ManaCost::parse("{0}").unwrap(),
        condition: None,
        additional: vec![green_card(), green_card()],
        spend_only_mana_from: None,
    })
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: size(),
            toughness: size(),
        },
    ))
}
