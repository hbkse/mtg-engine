//! Commander Legends: Battle for Baldur's Gate: the Gates that make one
//! color or another chosen one, and the gods that are indestructible at half
//! life.

use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, OracleId};
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

/// "This land enters tapped. As this land enters, choose a color other than
/// [its own]. {T}: Add [its own] or one mana of the chosen color."
pub fn chosen_color_gate(id: OracleId, name: &str, own: ManaType) -> CardDefinition {
    let others: Vec<&str> = [
        (ManaType::White, "White"),
        (ManaType::Blue, "Blue"),
        (ManaType::Black, "Black"),
        (ManaType::Red, "Red"),
        (ManaType::Green, "Green"),
    ]
    .into_iter()
    .filter(|(kind, _)| *kind != own)
    .map(|(_, color)| color)
    .collect();
    CardDefinition::land(id, name)
        .with_subtypes(&["Gate"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::as_enters_choose_among(
            EnterChoiceKind::Color,
            &others,
        ))
        .with_ability(crate::tap_mana_ability(Effect::produce(
            ManaProduce::ChoiceOrChosenColor { options: vec![own] },
        )))
}

/// "As long as your life total is less than or equal to half your starting
/// life total, [this] has indestructible." (Twice the life total against
/// the starting one: half an odd number isn't rounded.)
pub fn indestructible_at_half_life() -> Ability {
    let twice_your_life = Amount::Scaled(Box::new(Amount::LifeOf(PlayerRef::Controller)), 2);
    Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Minus(Box::new(Amount::StartingLife), Box::new(twice_your_life)),
            n: 0,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        },
    )
}
